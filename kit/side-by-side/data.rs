//! Interactive side-by-side pages for data display and scrolling components.
use std::rc::Rc;

use super::{Comparison, Grid};
use crate::ui::{
    App, AppContext as _, Axis, Context, Div, ElementId, Entity, FontWeight,
    InteractiveElement as _, IntoElement, ListHorizontalSizingBehavior, MouseButton,
    ParentElement as _, Pixels, ScrollHandle, ScrollStrategy, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, Task, UniformListScrollHandle,
    Window, base,
    component::{
        Disableable, Icon, IconName, IndexPath, Selectable as _, Sizable as _, Size,
        button::{Button, ButtonVariants as _},
        combobox::{Combobox, ComboboxEvent, ComboboxState},
        description_list::{DescriptionItem, DescriptionList},
        diff::{
            Diff, DiffAnnotation, DiffChangeIndicator, DiffEvent, DiffFile, DiffHoverHighlight,
            DiffHunkSeparator, DiffInlineUnit, DiffLinePosition, DiffLineRange, DiffMode, DiffSide,
            DiffState,
        },
        h_virtual_list,
        input::{Input, InputEvent, InputState},
        list::{List, ListDelegate, ListEvent, ListItem, ListState},
        menu::PopupMenuItem,
        scroll::{ScrollableElement as _, ScrollableMask, Scrollbar, ScrollbarPlacement},
        searchable_list::{
            SearchableGroup, SearchableListChange, SearchableListDelegate, SearchableListItem,
            SearchableVec,
        },
        select::{Select, SelectEvent, SelectState},
        table::{
            Column, ColumnSort, DataTable, Table, TableBody, TableCaption, TableCell,
            TableDelegate, TableEvent, TableFooter, TableHead, TableHeader, TableRow, TableState,
        },
        tag::Tag,
        tree::{TreeEvent, TreeItem, TreeState, tree},
        v_virtual_list,
    },
    div,
    prelude::FluentBuilder as _,
    px, size, uniform_list,
};

#[derive(Default)]
pub(super) struct State {
    diff: Option<DiffData>,
    list: Option<ListData>,
    tree: Option<TreeData>,
    list_item: ListItemData,
    description: DescriptionData,
    table: Option<TableData>,
    scroll: ScrollData,
    virtual_list: VirtualListData,
    searchable: Option<SearchableData>,
}

pub(super) fn render(
    slug: &str,
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    match slug {
        "diff" => render_diff(view, window, cx, grid),
        "list" => render_list(view, window, cx, grid),
        "tree" => render_tree(view, window, cx, grid),
        "list-item" => render_list_item(view, cx, grid),
        "description-list" => render_description_list(view, cx, grid),
        "table" => render_table(view, window, cx, grid),
        "scroll" => render_scroll(view, cx, grid),
        "virtual-list" => render_virtual_list(view, cx, grid),
        "searchable-list" => render_searchable_list(view, window, cx, grid),
        _ => unreachable!("unknown data page: {slug}"),
    }
}

fn colors(cx: &App) -> base::ColorTokens {
    base::Theme::global(cx).tokens.colors
}

fn controls_bar() -> Div {
    div().flex().flex_wrap().items_center().gap(px(6.)).w_full()
}

fn framed(cx: &App) -> Div {
    let c = colors(cx);
    div()
        .w_full()
        .border_1()
        .border_color(c.border)
        .bg(c.background)
        .overflow_hidden()
}

fn chip_button(
    id: impl Into<ElementId>,
    label: &'static str,
    selected: bool,
    cx: &Context<Comparison>,
    on_click: impl Fn(&mut Comparison, &mut Window, &mut Context<Comparison>) + 'static,
) -> Button {
    Button::new(id)
        .small()
        .outline()
        .label(label)
        .selected(selected)
        .accessibility_label(label)
        .on_click(cx.listener(move |view, _, window, cx| {
            on_click(view, window, cx);
            cx.notify();
        }))
}

fn icon_action(
    id: impl Into<ElementId>,
    icon: IconName,
    label: &'static str,
    cx: &Context<Comparison>,
    on_click: impl Fn(&mut Comparison, &mut Window, &mut Context<Comparison>) + 'static,
) -> Button {
    Button::new(id)
        .small()
        .outline()
        .icon(icon)
        .tooltip(label)
        .accessibility_label(label)
        .on_click(cx.listener(move |view, _, window, cx| {
            on_click(view, window, cx);
            cx.notify();
        }))
}

// ---------------------------------------------------------------------------
// 1. Diff
// ---------------------------------------------------------------------------

const SAMPLE_PATCH: &str = "\
--- a/layout.rs
+++ b/layout.rs
@@ -1,14 +1,16 @@
 pub struct Metrics {
     pub gap: f32,
-    pub inset: f32,
+    pub inset_x: f32,
+    pub inset_y: f32,
     pub min_width: f32,
 }
\x20
 impl Metrics {
     pub fn compact() -> Self {
         Self {
             gap: 6.0,
-            inset: 8.0,
+            inset_x: 10.0,
+            inset_y: 8.0,
             min_width: 320.0,
         }
     }
--- a/grid.rs
+++ b/grid.rs
@@ -4,7 +4,9 @@
 pub fn columns(width: f32) -> usize {
     if width >= 640.0 {
         3
-    } else {
+    } else if width >= 360.0 {
+        2
+    } else {
         1
     }
 }
";

const SAMPLE_CONFLICT: &str = concat!(
    "pub fn cache_limit() -> usize {\n",
    "<<<<<<< HEAD\n",
    "    let base = 128;\n",
    "    base * 2\n",
    "=======\n",
    "    let base = 256;\n",
    "    base * 4\n",
    ">>>>>>> next\n",
    "}\n",
);

const DIFF_INLINE: [(&str, Option<DiffInlineUnit>); 3] = [
    ("Words", Some(DiffInlineUnit::Word)),
    ("Chars", Some(DiffInlineUnit::Character)),
    ("Off", None),
];

const DIFF_INDICATORS: [(&str, DiffChangeIndicator); 3] = [
    ("Signs", DiffChangeIndicator::Signs),
    ("Bars", DiffChangeIndicator::Bars),
    ("None", DiffChangeIndicator::None),
];

const DIFF_SEPARATORS: [(&str, DiffHunkSeparator); 3] = [
    ("Header", DiffHunkSeparator::Metadata),
    ("Counts", DiffHunkSeparator::LineInfo),
    ("Rule", DiffHunkSeparator::Simple),
];

struct DiffNote {
    id: usize,
    position: DiffLinePosition,
    text: SharedString,
}

struct DiffData {
    state: Entity<DiffState>,
    patch_kind: usize,
    inline: usize,
    indicator: usize,
    separator: usize,
    line_number: bool,
    change_background: bool,
    soft_wrap: bool,
    notes: Vec<DiffNote>,
    next_note: usize,
    last_event: String,
    _sub: Subscription,
}

fn diff_files(kind: usize) -> Vec<DiffFile> {
    if kind == 1 {
        vec![
            DiffFile::parse_conflicts("config.rs", SAMPLE_CONFLICT)
                .expect("embedded conflict sample is valid"),
        ]
    } else {
        DiffFile::parse(SAMPLE_PATCH).expect("embedded sample patch is valid unified diff")
    }
}

fn build_diff_state(
    kind: usize,
    mode: DiffMode,
    inline: Option<DiffInlineUnit>,
    cx: &mut Context<Comparison>,
) -> (Entity<DiffState>, Subscription) {
    let files = diff_files(kind);
    let state = cx.new(|cx| {
        DiffState::new(files, cx)
            .with_mode(mode)
            .with_inline_unit(inline)
    });
    let sub = cx.subscribe(&state, |view, _, event: &DiffEvent, cx| {
        if let Some(diff) = &mut view.data.diff {
            diff.last_event = match event {
                DiffEvent::FileExpanded(path) => format!("Expanded {path}"),
                DiffEvent::FileCollapsed(path) => format!("Collapsed {path}"),
                DiffEvent::ConflictResolved(path, ix) => {
                    format!("Conflict #{} updated in {path}", ix + 1)
                }
                DiffEvent::SelectionEnded(range) => {
                    format!(
                        "Selected {}:{}-{}",
                        range.path(),
                        range.start(),
                        range.end()
                    )
                }
                DiffEvent::SelectionChanged(Some(range)) => {
                    format!("Range {}:{}-{}", range.path(), range.start(), range.end())
                }
                DiffEvent::SelectionChanged(None) => "Selection cleared".to_owned(),
                DiffEvent::SelectionStarted(range) => format!("Selecting {}", range.path()),
                DiffEvent::Scrolled => "Scrolled".to_owned(),
                _ => "Updated".to_owned(),
            };
            cx.notify();
        }
    });
    (state, sub)
}

fn ensure_diff<'a>(view: &'a mut Comparison, cx: &mut Context<Comparison>) -> &'a mut DiffData {
    if view.data.diff.is_none() {
        let (state, sub) = build_diff_state(0, DiffMode::Split, DIFF_INLINE[0].1, cx);
        view.data.diff = Some(DiffData {
            state,
            patch_kind: 0,
            inline: 0,
            indicator: 0,
            separator: 0,
            line_number: true,
            change_background: true,
            soft_wrap: false,
            notes: vec![DiffNote {
                id: 1,
                position: DiffLinePosition::new("layout.rs", DiffSide::Modified, 3),
                text: "Split horizontal and vertical inset.".into(),
            }],
            next_note: 2,
            last_event: "Ready".to_owned(),
            _sub: sub,
        });
    }
    view.data.diff.as_mut().expect("diff state initialized")
}

fn render_diff(
    view: &mut Comparison,
    _window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    ensure_diff(view, cx);
    let data = view.data.diff.as_ref().expect("diff state initialized");
    let state = data.state.clone();
    let mode = state.read(cx).mode();
    let patch_kind = data.patch_kind;
    let inline_ix = data.inline;
    let indicator_ix = data.indicator;
    let separator_ix = data.separator;
    let line_number = data.line_number;
    let change_background = data.change_background;
    let soft_wrap = data.soft_wrap;
    let note_count = data.notes.len();
    let last_event = data.last_event.clone();

    let patch_row = controls_bar()
        .child(chip_button(
            "diff-patch-multi",
            "Multi-file",
            patch_kind == 0,
            cx,
            |view, _, cx| {
                let data = ensure_diff(view, cx);
                data.patch_kind = 0;
                let files = diff_files(0);
                data.state.update(cx, |s, cx| s.set_files(files, cx));
                data.last_event = "Loaded multi-file patch".to_owned();
            },
        ))
        .child(chip_button(
            "diff-patch-conflict",
            "Conflict",
            patch_kind == 1,
            cx,
            |view, _, cx| {
                let data = ensure_diff(view, cx);
                data.patch_kind = 1;
                let files = diff_files(1);
                data.state.update(cx, |s, cx| s.set_files(files, cx));
                data.last_event = "Loaded merge conflict".to_owned();
            },
        ));

    let layout_row = controls_bar()
        .child(chip_button(
            "diff-mode-split",
            "Split",
            mode == DiffMode::Split,
            cx,
            |view, _, cx| {
                let data = ensure_diff(view, cx);
                data.state
                    .update(cx, |s, cx| s.set_mode(DiffMode::Split, cx));
                data.last_event = "Split mode".to_owned();
            },
        ))
        .child(chip_button(
            "diff-mode-unified",
            "Unified",
            mode == DiffMode::Unified,
            cx,
            |view, _, cx| {
                let data = ensure_diff(view, cx);
                data.state
                    .update(cx, |s, cx| s.set_mode(DiffMode::Unified, cx));
                data.last_event = "Unified mode".to_owned();
            },
        ))
        .child(chip_button(
            "diff-opt-lines",
            "Lines",
            line_number,
            cx,
            |view, _, cx| {
                let data = ensure_diff(view, cx);
                data.line_number = !data.line_number;
            },
        ))
        .child(chip_button(
            "diff-opt-bg",
            "Tint",
            change_background,
            cx,
            |view, _, cx| {
                let data = ensure_diff(view, cx);
                data.change_background = !data.change_background;
            },
        ))
        .child(chip_button(
            "diff-opt-wrap",
            "Wrap",
            soft_wrap,
            cx,
            |view, _, cx| {
                let data = ensure_diff(view, cx);
                data.soft_wrap = !data.soft_wrap;
            },
        ));

    let inline_row = controls_bar().children(DIFF_INLINE.into_iter().enumerate().map(
        |(ix, (label, unit))| {
            chip_button(
                format!("diff-inline-{ix}"),
                label,
                inline_ix == ix,
                cx,
                move |view, _, cx| {
                    let (kind, mode) = {
                        let data = ensure_diff(view, cx);
                        data.inline = ix;
                        (data.patch_kind, data.state.read(cx).mode())
                    };
                    let (next_state, sub) = build_diff_state(kind, mode, unit, cx);
                    let data = ensure_diff(view, cx);
                    data.state = next_state;
                    data._sub = sub;
                    data.last_event = format!("Inline: {label}");
                },
            )
        },
    ));

    let style_row = controls_bar()
        .children(
            DIFF_INDICATORS
                .into_iter()
                .enumerate()
                .map(|(ix, (label, _))| {
                    chip_button(
                        format!("diff-ind-{ix}"),
                        label,
                        indicator_ix == ix,
                        cx,
                        move |view, _, cx| {
                            ensure_diff(view, cx).indicator = ix;
                        },
                    )
                }),
        )
        .children(
            DIFF_SEPARATORS
                .into_iter()
                .enumerate()
                .map(|(ix, (label, _))| {
                    chip_button(
                        format!("diff-sep-{ix}"),
                        label,
                        separator_ix == ix,
                        cx,
                        move |view, _, cx| {
                            ensure_diff(view, cx).separator = ix;
                        },
                    )
                }),
        );

    let nav_row = controls_bar()
        .child(icon_action(
            "diff-prev-change",
            IconName::ArrowUp,
            "Previous change",
            cx,
            |view, _, cx| {
                let data = ensure_diff(view, cx);
                data.state.update(cx, |s, cx| s.previous_change(cx));
                data.last_event = "Previous change".to_owned();
            },
        ))
        .child(icon_action(
            "diff-next-change",
            IconName::ArrowDown,
            "Next change",
            cx,
            |view, _, cx| {
                let data = ensure_diff(view, cx);
                data.state.update(cx, |s, cx| s.next_change(cx));
                data.last_event = "Next change".to_owned();
            },
        ))
        .child(chip_button(
            "diff-expand-files",
            "Expand",
            false,
            cx,
            |view, _, cx| {
                let data = ensure_diff(view, cx);
                data.state
                    .update(cx, |s, cx| s.set_all_files_collapsed(false, cx));
                data.last_event = "Expanded files".to_owned();
            },
        ))
        .child(chip_button(
            "diff-collapse-files",
            "Collapse",
            false,
            cx,
            |view, _, cx| {
                let data = ensure_diff(view, cx);
                data.state
                    .update(cx, |s, cx| s.set_all_files_collapsed(true, cx));
                data.last_event = "Collapsed files".to_owned();
            },
        ));

    let annotations: Vec<DiffAnnotation> = data
        .notes
        .iter()
        .map(|note| DiffAnnotation::line(format!("diff-note-{}", note.id), note.position.clone()))
        .collect();
    let notes_snapshot: Vec<(usize, SharedString)> = data
        .notes
        .iter()
        .map(|note| (note.id, note.text.clone()))
        .collect();
    let entity = cx.entity();
    let entity_add = entity.clone();

    let diff_view = framed(cx).h(px(340.)).child(
        Diff::new(&state)
            .line_number(line_number)
            .change_background(change_background)
            .soft_wrap(soft_wrap)
            .change_indicator(DIFF_INDICATORS[indicator_ix].1)
            .hunk_separator(DIFF_SEPARATORS[separator_ix].1)
            .hover_highlight(DiffHoverHighlight::Both)
            .annotations(annotations)
            .render_annotation(move |annotation, _, cx| {
                let c = colors(cx);
                let id_str = annotation.id().to_string();
                let note_id = id_str
                    .strip_prefix("diff-note-")
                    .and_then(|s| s.parse::<usize>().ok());
                let body = note_id
                    .and_then(|id| notes_snapshot.iter().find(|(nid, _)| *nid == id))
                    .map(|(_, text)| text.clone())
                    .unwrap_or_else(|| "Review note".into());
                let owner = entity.clone();
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .px(px(10.))
                    .py(px(6.))
                    .border_y_1()
                    .border_color(c.border)
                    .bg(c.muted)
                    .child(div().text_size(px(12.)).child(body))
                    .when_some(note_id, |row, id| {
                        row.child(
                            Button::new(format!("dismiss-note-{id}"))
                                .xsmall()
                                .ghost()
                                .icon(IconName::Close)
                                .tooltip("Remove note")
                                .accessibility_label("Remove note")
                                .on_click(move |_, _, cx| {
                                    owner.update(cx, |view, cx| {
                                        if let Some(diff) = &mut view.data.diff {
                                            diff.notes.retain(|n| n.id != id);
                                            diff.last_event = format!("Removed note #{id}");
                                            cx.notify();
                                        }
                                    });
                                }),
                        )
                    })
            })
            .on_add_annotation(move |range: &DiffLineRange, _, cx| {
                let range = range.clone();
                entity_add.update(cx, |view, cx| {
                    if let Some(diff) = &mut view.data.diff {
                        let id = diff.next_note;
                        diff.next_note += 1;
                        let pos = DiffLinePosition::new(
                            range.path().clone(),
                            range.end_side(),
                            range.end(),
                        );
                        diff.notes.push(DiffNote {
                            id,
                            position: pos,
                            text: format!("Note #{id} on {}:{}", range.path(), range.end()).into(),
                        });
                        diff.last_event = format!("Added note #{id}");
                        cx.notify();
                    }
                });
            }),
    );

    let page = grid
        .page()
        .child(grid.section(
            "Options",
            [],
            view,
            cx,
            [
                grid.row("Patch", patch_row),
                grid.row("Layout", layout_row),
                grid.row("Inline", inline_row),
                grid.row("Markers", style_row),
                grid.row("Actions", nav_row),
            ],
        ))
        .child(grid.section(
            "Diff",
            [],
            view,
            cx,
            [div().w_full().py(px(8.)).child(diff_view)],
        ));

    let mode_label = if mode == DiffMode::Split {
        "Split"
    } else {
        "Unified"
    };
    let patch_label = if patch_kind == 0 {
        "Multi-file"
    } else {
        "Conflict"
    };
    let status = format!("{mode_label} · {patch_label} · {note_count} notes · {last_event}");
    (status, page)
}

// ---------------------------------------------------------------------------
// 2. List
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct EntryRow {
    id: usize,
    group: &'static str,
    title: SharedString,
    detail: SharedString,
}

struct EntryListDelegate {
    sections: bool,
    all: Vec<EntryRow>,
    filtered: Vec<Vec<EntryRow>>,
    selected: Option<IndexPath>,
    confirmed: Option<usize>,
    loading: bool,
    query: String,
    next_id: usize,
}

impl EntryListDelegate {
    fn new(sections: bool) -> Self {
        let groups = ["Core", "Layout", "Input"];
        let names = [
            ("Button", "Trigger actions"),
            ("Switch", "Binary toggle"),
            ("Slider", "Continuous range"),
            ("Badge", "Status counter"),
            ("Stack", "Linear flow"),
            ("Grid", "Responsive columns"),
            ("Scroll", "Viewport rail"),
            ("Split", "Resizable panes"),
            ("Text", "Single-line entry"),
            ("Select", "Single choice"),
            ("Combo", "Filtered choice"),
            ("Date", "Calendar value"),
        ];
        let all: Vec<EntryRow> = names
            .into_iter()
            .enumerate()
            .map(|(i, (title, detail))| EntryRow {
                id: i + 1,
                group: groups[i / 4],
                title: title.into(),
                detail: detail.into(),
            })
            .collect();
        let next_id = all.len() + 1;
        let mut this = Self {
            sections,
            all,
            filtered: Vec::new(),
            selected: Some(IndexPath::default()),
            confirmed: None,
            loading: false,
            query: String::new(),
            next_id,
        };
        this.apply_filter("");
        this
    }

    fn apply_filter(&mut self, query: &str) {
        self.query = query.trim().to_lowercase();
        let matched: Vec<EntryRow> = self
            .all
            .iter()
            .filter(|row| {
                self.query.is_empty()
                    || row.title.to_lowercase().contains(&self.query)
                    || row.detail.to_lowercase().contains(&self.query)
                    || row.group.to_lowercase().contains(&self.query)
            })
            .cloned()
            .collect();
        if self.sections {
            let mut grouped = Vec::new();
            for group in ["Core", "Layout", "Input"] {
                let items: Vec<EntryRow> = matched
                    .iter()
                    .filter(|row| row.group == group)
                    .cloned()
                    .collect();
                if !items.is_empty() {
                    grouped.push(items);
                }
            }
            self.filtered = grouped;
        } else {
            self.filtered = if matched.is_empty() {
                Vec::new()
            } else {
                vec![matched]
            };
        }
    }

    fn push_entry(&mut self) -> SharedString {
        let id = self.next_id;
        self.next_id += 1;
        let group = ["Core", "Layout", "Input"][id % 3];
        let title: SharedString = format!("Entry {id}").into();
        self.all.push(EntryRow {
            id,
            group,
            title: title.clone(),
            detail: format!("Added in {group}").into(),
        });
        let q = self.query.clone();
        self.apply_filter(&q);
        title
    }

    fn entry(&self, ix: IndexPath) -> Option<&EntryRow> {
        self.filtered.get(ix.section)?.get(ix.row)
    }

    fn visible_count(&self) -> usize {
        self.filtered.iter().map(Vec::len).sum()
    }
}

impl ListDelegate for EntryListDelegate {
    type Item = ListItem;

    fn perform_search(
        &mut self,
        query: &str,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> Task<()> {
        self.apply_filter(query);
        Task::ready(())
    }

    fn sections_count(&self, _: &App) -> usize {
        self.filtered.len()
    }

    fn items_count(&self, section: usize, _: &App) -> usize {
        self.filtered.get(section).map_or(0, Vec::len)
    }

    fn render_item(
        &mut self,
        ix: IndexPath,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<Self::Item> {
        let row = self.entry(ix)?.clone();
        let c = colors(cx);
        let selected = self.selected == Some(ix);
        let confirmed = self.confirmed == Some(row.id);
        let kind = if self.sections { "sec" } else { "flat" };
        Some(
            ListItem::new(format!("list-{kind}-row-{}", row.id))
                .selected(selected)
                .check_icon(IconName::Check)
                .confirmed(confirmed)
                .py(px(6.))
                .px(px(10.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.))
                        .w_full()
                        .child(div().text_size(px(13.)).child(row.title.clone()))
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(c.muted_foreground)
                                .child(row.detail.clone()),
                        ),
                ),
        )
    }

    fn render_section_header(
        &mut self,
        section: usize,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<impl IntoElement> {
        if !self.sections {
            return None;
        }
        let group = self.filtered.get(section)?.first()?.group;
        let c = colors(cx);
        Some(
            div()
                .px(px(10.))
                .py(px(4.))
                .bg(c.muted)
                .text_size(px(11.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(c.muted_foreground)
                .child(group),
        )
    }

    fn render_section_footer(
        &mut self,
        section: usize,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<impl IntoElement> {
        if !self.sections {
            return None;
        }
        let count = self.filtered.get(section)?.len();
        let c = colors(cx);
        Some(
            div()
                .px(px(10.))
                .py(px(3.))
                .border_b_1()
                .border_color(c.border)
                .text_size(px(11.))
                .text_color(c.muted_foreground)
                .child(format!("{count} items")),
        )
    }

    fn loading(&self, _: &App) -> bool {
        self.loading
    }

    fn set_selected_index(
        &mut self,
        ix: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
        self.selected = ix;
    }

    fn confirm(&mut self, _: bool, _: &mut Window, _: &mut Context<ListState<Self>>) {
        if let Some(ix) = self.selected
            && let Some(row) = self.entry(ix)
        {
            self.confirmed = Some(row.id);
        }
    }
}

struct ListData {
    flat: Entity<ListState<EntryListDelegate>>,
    sectioned: Entity<ListState<EntryListDelegate>>,
    searchable: bool,
    selectable: bool,
    loading: bool,
    confirms: usize,
    last_event: String,
    _subs: Vec<Subscription>,
}

fn ensure_list<'a>(
    view: &'a mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
) -> &'a mut ListData {
    if view.data.list.is_none() {
        let flat =
            cx.new(|cx| ListState::new(EntryListDelegate::new(false), window, cx).searchable(true));
        let sectioned = cx.new(|cx| ListState::new(EntryListDelegate::new(true), window, cx));
        let sub_flat = cx.subscribe(&flat, |view, state, event: &ListEvent, cx| {
            let label = match *event {
                ListEvent::Select(ix) => state
                    .read(cx)
                    .delegate()
                    .entry(ix)
                    .map(|e| format!("Selected {}", e.title))
                    .unwrap_or_else(|| "Selected".to_owned()),
                ListEvent::Confirm(ix) => {
                    if let Some(list) = &mut view.data.list {
                        list.confirms += 1;
                    }
                    state
                        .read(cx)
                        .delegate()
                        .entry(ix)
                        .map(|e| format!("Confirmed {}", e.title))
                        .unwrap_or_else(|| "Confirmed".to_owned())
                }
                ListEvent::Cancel => "Cancelled".to_owned(),
            };
            if let Some(list) = &mut view.data.list {
                list.last_event = label;
            }
            cx.notify();
        });
        let sub_sec = cx.subscribe(&sectioned, |view, state, event: &ListEvent, cx| {
            let label = match *event {
                ListEvent::Select(ix) => state
                    .read(cx)
                    .delegate()
                    .entry(ix)
                    .map(|e| format!("Section: {}", e.title))
                    .unwrap_or_else(|| "Section select".to_owned()),
                ListEvent::Confirm(ix) => {
                    if let Some(list) = &mut view.data.list {
                        list.confirms += 1;
                    }
                    state
                        .read(cx)
                        .delegate()
                        .entry(ix)
                        .map(|e| format!("Opened {}", e.title))
                        .unwrap_or_else(|| "Opened".to_owned())
                }
                ListEvent::Cancel => "Cancelled".to_owned(),
            };
            if let Some(list) = &mut view.data.list {
                list.last_event = label;
            }
            cx.notify();
        });
        view.data.list = Some(ListData {
            flat,
            sectioned,
            searchable: true,
            selectable: true,
            loading: false,
            confirms: 0,
            last_event: "Ready".to_owned(),
            _subs: vec![sub_flat, sub_sec],
        });
    }
    view.data.list.as_mut().expect("list state initialized")
}

fn render_list(
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    ensure_list(view, window, cx);
    let data = view.data.list.as_ref().expect("list state initialized");
    let flat = data.flat.clone();
    let sectioned = data.sectioned.clone();
    let searchable = data.searchable;
    let selectable = data.selectable;
    let loading = data.loading;
    let confirms = data.confirms;
    let last_event = data.last_event.clone();
    let visible = flat.read(cx).delegate().visible_count();

    let options_row = controls_bar()
        .child(chip_button(
            "list-opt-search",
            "Searchable",
            searchable,
            cx,
            |view, window, cx| {
                let data = ensure_list(view, window, cx);
                data.searchable = !data.searchable;
                let on = data.searchable;
                data.flat.update(cx, |s, cx| s.set_searchable(on, cx));
            },
        ))
        .child(chip_button(
            "list-opt-select",
            "Selectable",
            selectable,
            cx,
            |view, window, cx| {
                let data = ensure_list(view, window, cx);
                data.selectable = !data.selectable;
                let on = data.selectable;
                data.flat.update(cx, |s, cx| s.set_selectable(on, cx));
            },
        ))
        .child(chip_button(
            "list-opt-loading",
            "Loading",
            loading,
            cx,
            |view, window, cx| {
                let data = ensure_list(view, window, cx);
                data.loading = !data.loading;
                let on = data.loading;
                data.flat.update(cx, |s, cx| {
                    s.delegate_mut().loading = on;
                    cx.notify();
                });
            },
        ))
        .child(chip_button(
            "list-opt-clear",
            "Clear query",
            false,
            cx,
            |view, window, cx| {
                let data = ensure_list(view, window, cx);
                data.flat.update(cx, |s, cx| s.set_query("", window, cx));
                data.last_event = "Cleared query".to_owned();
            },
        ));

    let actions_row = controls_bar()
        .child(chip_button(
            "list-jump-top",
            "Top",
            false,
            cx,
            |view, window, cx| {
                let data = ensure_list(view, window, cx);
                data.flat.update(cx, |s, cx| {
                    s.scroll_to_item(IndexPath::default(), ScrollStrategy::Top, window, cx);
                });
                data.last_event = "Scrolled to top".to_owned();
            },
        ))
        .child(chip_button(
            "list-jump-end",
            "End",
            false,
            cx,
            |view, window, cx| {
                let data = ensure_list(view, window, cx);
                data.flat.update(cx, |s, cx| {
                    let count = s.delegate().items_count(0, cx);
                    if count > 0 {
                        s.scroll_to_item(
                            IndexPath::default().row(count - 1),
                            ScrollStrategy::Bottom,
                            window,
                            cx,
                        );
                    }
                });
                data.last_event = "Scrolled to end".to_owned();
            },
        ))
        .child(icon_action(
            "list-add-item",
            IconName::Plus,
            "Add entry",
            cx,
            |view, window, cx| {
                let data = ensure_list(view, window, cx);
                let title = data.flat.update(cx, |s, cx| {
                    let title = s.delegate_mut().push_entry();
                    cx.notify();
                    title
                });
                data.sectioned.update(cx, |s, cx| {
                    s.delegate_mut().push_entry();
                    cx.notify();
                });
                data.last_event = format!("Added {title}");
            },
        ));

    let flat_view = framed(cx)
        .h(px(260.))
        .child(List::new(&flat).search_placeholder("Filter entries..."));
    let sectioned_view = framed(cx).h(px(240.)).child(List::new(&sectioned));

    let page = grid
        .page()
        .child(grid.section(
            "Controls",
            [],
            view,
            cx,
            [
                grid.row("Options", options_row),
                grid.row("Actions", actions_row),
            ],
        ))
        .child(grid.section(
            "Searchable",
            [],
            view,
            cx,
            [div().w_full().py(px(8.)).child(flat_view)],
        ))
        .child(grid.section(
            "Sections",
            [],
            view,
            cx,
            [div().w_full().py(px(8.)).child(sectioned_view)],
        ));

    let status = format!("{visible} shown · {confirms} confirmed · {last_event}");
    (status, page)
}

// ---------------------------------------------------------------------------
// 3. Tree
// ---------------------------------------------------------------------------

struct TreeData {
    state: Entity<TreeState>,
    show_counts: bool,
    last_action: String,
    _subs: Vec<Subscription>,
}

fn sample_tree_items(expanded: bool) -> Vec<TreeItem> {
    vec![
        TreeItem::new("workspace", "workspace")
            .expanded(true)
            .children([
                TreeItem::new("workspace/core", "core")
                    .expanded(expanded)
                    .children([
                        TreeItem::new("workspace/core/state.rs", "state.rs"),
                        TreeItem::new("workspace/core/events.rs", "events.rs"),
                        TreeItem::new("workspace/core/legacy.rs", "legacy.rs").disabled(true),
                    ]),
                TreeItem::new("workspace/views", "views")
                    .expanded(expanded)
                    .children([
                        TreeItem::new("workspace/views/list.rs", "list.rs"),
                        TreeItem::new("workspace/views/table.rs", "table.rs"),
                    ]),
                TreeItem::new("workspace/lib.rs", "lib.rs"),
            ]),
        TreeItem::new("docs", "docs").expanded(expanded).children([
            TreeItem::new("docs/guide.md", "guide.md"),
            TreeItem::new("docs/changelog.md", "changelog.md"),
        ]),
        TreeItem::new("Cargo.toml", "Cargo.toml"),
    ]
}

fn ensure_tree<'a>(view: &'a mut Comparison, cx: &mut Context<Comparison>) -> &'a mut TreeData {
    if view.data.tree.is_none() {
        let state = cx.new(|cx| TreeState::new(cx).items(sample_tree_items(false)));
        let sub = cx.subscribe(&state, |view, _, event: &TreeEvent, cx| {
            let label = match event {
                TreeEvent::Expanded(id) => format!("Expanded {id}"),
                TreeEvent::Collapsed(id) => format!("Collapsed {id}"),
            };
            if let Some(tree_data) = &mut view.data.tree {
                tree_data.last_action = label;
            }
            cx.notify();
        });
        let obs = cx.observe(&state, |_, _, cx| cx.notify());
        view.data.tree = Some(TreeData {
            state,
            show_counts: true,
            last_action: "Right-click any row for menu".to_owned(),
            _subs: vec![sub, obs],
        });
    }
    view.data.tree.as_mut().expect("tree state initialized")
}

fn render_tree(
    view: &mut Comparison,
    _window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    ensure_tree(view, cx);
    let data = view.data.tree.as_ref().expect("tree state initialized");
    let state = data.state.clone();
    let show_counts = data.show_counts;
    let last_action = data.last_action.clone();
    let selected_path = state
        .read(cx)
        .selected_entry()
        .map(|entry| entry.item().id.to_string())
        .unwrap_or_else(|| "None".to_owned());

    let controls_row = controls_bar()
        .child(chip_button(
            "tree-expand-all",
            "Expand all",
            false,
            cx,
            |view, _, cx| {
                let data = ensure_tree(view, cx);
                data.state
                    .update(cx, |s, cx| s.set_items(sample_tree_items(true), cx));
                data.last_action = "Expanded all folders".to_owned();
            },
        ))
        .child(chip_button(
            "tree-collapse-all",
            "Collapse all",
            false,
            cx,
            |view, _, cx| {
                let data = ensure_tree(view, cx);
                data.state
                    .update(cx, |s, cx| s.set_items(sample_tree_items(false), cx));
                data.last_action = "Collapsed subfolders".to_owned();
            },
        ))
        .child(chip_button(
            "tree-toggle-counts",
            "Counts",
            show_counts,
            cx,
            |view, _, cx| {
                let data = ensure_tree(view, cx);
                data.show_counts = !data.show_counts;
            },
        ));

    let entity = cx.entity();
    let tree_view = framed(cx).h(px(260.)).child(
        tree(&state, move |ix, entry, _selected, _, cx| {
            let c = colors(cx);
            let folder = entry.is_folder();
            let count = entry.item().children.len();
            let chevron = if !folder {
                None
            } else if entry.is_expanded() {
                Some(IconName::ChevronDown)
            } else {
                Some(IconName::ChevronRight)
            };
            let glyph = if !folder {
                IconName::File
            } else if entry.is_expanded() {
                IconName::FolderOpen
            } else {
                IconName::Folder
            };
            let row = ListItem::new(("tree-row", ix))
                .h(px(28.))
                .py_0()
                .pl(px(8. + 16. * entry.depth() as f32))
                .pr(px(8.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(
                            div()
                                .w(px(14.))
                                .flex_none()
                                .when_some(chevron, |slot, icon| {
                                    slot.child(
                                        Icon::new(icon).xsmall().text_color(c.muted_foreground),
                                    )
                                }),
                        )
                        .child(Icon::new(glyph).small().text_color(c.muted_foreground))
                        .child(div().text_size(px(13.)).child(entry.item().label.clone())),
                );
            if folder && show_counts {
                row.suffix(move |_, cx| {
                    div()
                        .text_size(px(11.))
                        .text_color(colors(cx).muted_foreground)
                        .child(format!("{count}"))
                })
            } else {
                row
            }
        })
        .context_menu(move |_, entry, menu, _, _| {
            let path = entry.item().id.to_string();
            let label = entry.item().label.to_string();
            let owner_a = entity.clone();
            let owner_b = entity.clone();
            let path_a = path.clone();
            menu.item(PopupMenuItem::new("Inspect").on_click(move |_, _, cx| {
                owner_a.update(cx, |view, cx| {
                    if let Some(tree_data) = &mut view.data.tree {
                        tree_data.last_action = format!("Inspected {path_a}");
                        cx.notify();
                    }
                });
            }))
            .item(PopupMenuItem::new("Copy name").on_click(move |_, _, cx| {
                owner_b.update(cx, |view, cx| {
                    if let Some(tree_data) = &mut view.data.tree {
                        tree_data.last_action = format!("Copied {label}");
                        cx.notify();
                    }
                });
            }))
        }),
    );

    let page = grid
        .page()
        .child(grid.section(
            "Controls",
            [],
            view,
            cx,
            [grid.row("Folders", controls_row)],
        ))
        .child(grid.section(
            "Tree",
            [],
            view,
            cx,
            [div().w_full().py(px(8.)).child(tree_view)],
        ));

    let status = format!("Selected: {selected_path} · {last_action}");
    (status, page)
}

// ---------------------------------------------------------------------------
// 4. List Item
// ---------------------------------------------------------------------------

struct ListItemData {
    selected: usize,
    confirmed: [bool; 3],
    secondary: bool,
    clicks: usize,
    last: String,
}

impl Default for ListItemData {
    fn default() -> Self {
        Self {
            selected: 1,
            confirmed: [false, true, false],
            secondary: true,
            clicks: 0,
            last: "Click any row".to_owned(),
        }
    }
}

fn render_list_item(
    view: &mut Comparison,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    let c = colors(cx);
    let selected = view.data.list_item.selected;
    let confirmed = view.data.list_item.confirmed;
    let secondary = view.data.list_item.secondary;
    let clicks = view.data.list_item.clicks;
    let last = view.data.list_item.last.clone();

    let selection_list = framed(cx).child(
        div().flex().flex_col().children(
            [
                ("Inbox", "12 unread"),
                ("Drafts", "3 saved"),
                ("Archive", "48 items"),
            ]
            .into_iter()
            .enumerate()
            .map(|(ix, (title, meta))| {
                ListItem::new(format!("li-sel-{ix}"))
                    .selected(selected == ix)
                    .py(px(8.))
                    .px(px(12.))
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.data.list_item.selected = ix;
                        view.data.list_item.clicks += 1;
                        view.data.list_item.last = format!("Selected {title}");
                        cx.notify();
                    }))
                    .suffix(move |_, cx| {
                        div()
                            .text_size(px(11.))
                            .text_color(colors(cx).muted_foreground)
                            .child(meta)
                    })
                    .child(title)
            }),
        ),
    );

    let confirmed_list = framed(cx).child(
        div()
            .flex()
            .flex_col()
            .children(
                ["Show toolbar", "Compact density", "Auto wrap"]
                    .into_iter()
                    .enumerate()
                    .map(|(ix, title)| {
                        ListItem::new(format!("li-check-{ix}"))
                            .check_icon(IconName::Check)
                            .confirmed(confirmed[ix])
                            .py(px(8.))
                            .px(px(12.))
                            .on_click(cx.listener(move |view, _, _, cx| {
                                view.data.list_item.confirmed[ix] =
                                    !view.data.list_item.confirmed[ix];
                                view.data.list_item.clicks += 1;
                                let state = if view.data.list_item.confirmed[ix] {
                                    "Checked"
                                } else {
                                    "Unchecked"
                                };
                                view.data.list_item.last = format!("{state} {title}");
                                cx.notify();
                            }))
                            .child(title)
                    }),
            )
            .child(ListItem::new("li-sep-1").separator())
            .child(
                ListItem::new("li-secondary")
                    .secondary_selected(secondary)
                    .py(px(8.))
                    .px(px(12.))
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.data.list_item.secondary = !view.data.list_item.secondary;
                        view.data.list_item.clicks += 1;
                        view.data.list_item.last = "Toggled secondary highlight".to_owned();
                        cx.notify();
                    }))
                    .suffix(|_, cx| {
                        div()
                            .text_size(px(11.))
                            .text_color(colors(cx).muted_foreground)
                            .child("Secondary")
                    })
                    .child("Context target"),
            )
            .child(
                Disableable::disabled(ListItem::new("li-disabled"), true)
                    .py(px(8.))
                    .px(px(12.))
                    .suffix(|_, cx| {
                        div()
                            .text_size(px(11.))
                            .text_color(colors(cx).muted_foreground)
                            .child("Locked")
                    })
                    .child("Disabled row"),
            ),
    );

    let rich_list = framed(cx).child(
        div().flex().flex_col().children(
            [
                (IconName::Folder, "Source files", "Modified today", "24"),
                (IconName::File, "Manifest", "Workspace config", "1 KB"),
            ]
            .into_iter()
            .enumerate()
            .map(|(ix, (icon, title, subtitle, badge))| {
                ListItem::new(format!("li-rich-{ix}"))
                    .py(px(8.))
                    .px(px(12.))
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.data.list_item.clicks += 1;
                        view.data.list_item.last = format!("Opened {title}");
                        cx.notify();
                    }))
                    .suffix(move |_, _| text_tag(Tag::secondary().xsmall(), badge))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .child(Icon::new(icon).small().text_color(c.muted_foreground))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .child(div().text_size(px(13.)).child(title))
                                    .child(
                                        div()
                                            .text_size(px(11.))
                                            .text_color(c.muted_foreground)
                                            .child(subtitle),
                                    ),
                            ),
                    )
            }),
        ),
    );

    let checked_count = confirmed.into_iter().filter(|on| *on).count();
    let page = grid
        .page()
        .child(grid.section(
            "Selection",
            [],
            view,
            cx,
            [div().w_full().py(px(8.)).child(selection_list)],
        ))
        .child(grid.section(
            "States",
            [],
            view,
            cx,
            [div().w_full().py(px(8.)).child(confirmed_list)],
        ))
        .child(grid.section(
            "Rich Rows",
            [],
            view,
            cx,
            [div().w_full().py(px(8.)).child(rich_list)],
        ));

    let status = format!("{checked_count}/3 checked · {clicks} clicks · {last}");
    (status, page)
}

// ---------------------------------------------------------------------------
// 5. Description List
// ---------------------------------------------------------------------------

const DL_SIZES: [(&str, Size); 4] = [
    ("XS", Size::XSmall),
    ("S", Size::Small),
    ("M", Size::Medium),
    ("L", Size::Large),
];

struct DescriptionData {
    vertical: bool,
    bordered: bool,
    columns: usize,
    size_ix: usize,
    active_status: bool,
}

impl Default for DescriptionData {
    fn default() -> Self {
        Self {
            vertical: false,
            bordered: true,
            columns: 2,
            size_ix: 2,
            active_status: true,
        }
    }
}

fn render_description_list(
    view: &mut Comparison,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    let dl = &view.data.description;
    let vertical = dl.vertical;
    let bordered = dl.bordered;
    let columns = dl.columns;
    let size_ix = dl.size_ix;
    let active_status = dl.active_status;
    let (size_label, size_val) = DL_SIZES[size_ix];

    let layout_row = controls_bar()
        .child(chip_button(
            "dl-axis-h",
            "Horizontal",
            !vertical,
            cx,
            |view, _, _| {
                view.data.description.vertical = false;
            },
        ))
        .child(chip_button(
            "dl-axis-v",
            "Vertical",
            vertical,
            cx,
            |view, _, _| {
                view.data.description.vertical = true;
            },
        ))
        .child(chip_button(
            "dl-bordered",
            "Bordered",
            bordered,
            cx,
            |view, _, _| {
                view.data.description.bordered = !view.data.description.bordered;
            },
        ));

    let cols_row = controls_bar().children([1usize, 2, 3].into_iter().map(|count| {
        let label: &'static str = match count {
            1 => "1 col",
            2 => "2 cols",
            _ => "3 cols",
        };
        chip_button(
            format!("dl-col-{count}"),
            label,
            columns == count,
            cx,
            move |view, _, _| {
                view.data.description.columns = count;
            },
        )
    }));

    let size_row =
        controls_bar().children(DL_SIZES.into_iter().enumerate().map(|(ix, (label, _))| {
            chip_button(
                format!("dl-size-{ix}"),
                label,
                size_ix == ix,
                cx,
                move |view, _, _| {
                    view.data.description.size_ix = ix;
                },
            )
        }));

    let status_control = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .child(if active_status {
            text_tag(Tag::success().xsmall(), "Active")
        } else {
            text_tag(Tag::warning().xsmall(), "Paused")
        })
        .child(
            Button::new("dl-toggle-status")
                .xsmall()
                .outline()
                .label(if active_status { "Pause" } else { "Resume" })
                .on_click(cx.listener(|view, _, _, cx| {
                    view.data.description.active_status = !view.data.description.active_status;
                    cx.notify();
                })),
        )
        .into_any_element();

    let axis = if vertical {
        Axis::Vertical
    } else {
        Axis::Horizontal
    };
    let preview = div().w_full().py(px(8.)).child(
        div().id("dl-preview").w_full().child(
            DescriptionList::new()
                .layout(axis)
                .bordered(bordered)
                .columns(columns)
                .label_width(px(88.))
                .with_size(size_val)
                .item("Name", "Grid Runner", 1)
                .item("Version", "1.4.2", 1)
                .child(DescriptionItem::new("State").value(status_control).span(1))
                .separator()
                .item("Targets", "macOS, Linux, Windows, Web", columns)
                .item(
                    "Notes",
                    "Structured key-value pairs with optional column spans.",
                    columns,
                ),
        ),
    );

    let plain_ref = div().w_full().py(px(8.)).child(
        div().id("dl-plain-ref").w_full().child(
            DescriptionList::vertical()
                .columns(2)
                .with_size(Size::Small)
                .item("Region", "North", 1)
                .item("Latency", "18 ms", 1),
        ),
    );

    let page = grid
        .page()
        .child(grid.section(
            "Options",
            [],
            view,
            cx,
            [
                grid.row("Layout", layout_row),
                grid.row("Columns", cols_row),
                grid.row("Size", size_row),
            ],
        ))
        .child(grid.section("Interactive", [], view, cx, [preview]))
        .child(grid.section("Compact Vertical", [], view, cx, [plain_ref]));

    let axis_label = if vertical { "Vertical" } else { "Horizontal" };
    let border_label = if bordered { "Bordered" } else { "Plain" };
    let status = format!("{axis_label} · {border_label} · {columns} cols · {size_label}");
    (status, page)
}

// ---------------------------------------------------------------------------
// 6. Table & DataTable
// ---------------------------------------------------------------------------

const REGIONS: [&str; 4] = ["All", "North", "West", "East"];

#[derive(Clone)]
struct MetricRow {
    id: usize,
    name: SharedString,
    region: &'static str,
    status: &'static str,
    latency_ms: usize,
}

struct MetricsDelegate {
    all: Vec<MetricRow>,
    rows: Vec<MetricRow>,
    region_filter: usize,
    sort_col: usize,
    sort_dir: ColumnSort,
}

impl MetricsDelegate {
    fn new() -> Self {
        let regions = ["North", "West", "East"];
        let statuses = ["Healthy", "Degraded", "Idle"];
        let all: Vec<MetricRow> = (1..=48)
            .map(|id| MetricRow {
                id,
                name: format!("Node {id:02}").into(),
                region: regions[(id - 1) % regions.len()],
                status: statuses[(id * 5) % statuses.len()],
                latency_ms: 12 + ((id * 17) % 140),
            })
            .collect();
        let mut this = Self {
            rows: all.clone(),
            all,
            region_filter: 0,
            sort_col: 0,
            sort_dir: ColumnSort::Ascending,
        };
        this.rebuild();
        this
    }

    fn set_region(&mut self, region_ix: usize) {
        self.region_filter = region_ix;
        self.rebuild();
    }

    fn sort_by(&mut self, col_ix: usize, sort: ColumnSort) {
        self.sort_col = col_ix;
        self.sort_dir = sort;
        self.rebuild();
    }

    fn rebuild(&mut self) {
        let region = REGIONS[self.region_filter];
        self.rows = self
            .all
            .iter()
            .filter(|row| self.region_filter == 0 || row.region == region)
            .cloned()
            .collect();
        let descending = self.sort_dir == ColumnSort::Descending;
        match self.sort_col {
            0 => self.rows.sort_by_key(|r| r.id),
            1 => self.rows.sort_by(|a, b| a.name.cmp(&b.name)),
            2 => self.rows.sort_by(|a, b| a.region.cmp(b.region)),
            _ => self.rows.sort_by_key(|r| r.latency_ms),
        }
        if descending {
            self.rows.reverse();
        }
    }

    fn cell_text(&self, row_ix: usize, col_ix: usize) -> Option<SharedString> {
        let row = self.rows.get(row_ix)?;
        Some(match col_ix {
            0 => format!("#{:02}", row.id).into(),
            1 => row.name.clone(),
            2 => row.region.into(),
            _ => format!("{} ms", row.latency_ms).into(),
        })
    }
}

impl TableDelegate for MetricsDelegate {
    fn columns_count(&self, _: &App) -> usize {
        4
    }

    fn rows_count(&self, _: &App) -> usize {
        self.rows.len()
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        match col_ix {
            0 => Column::new("id", "ID").width(px(64.)).ascending(),
            1 => Column::new("name", "Node").width(px(110.)).sortable(),
            2 => Column::new("region", "Region").width(px(90.)).sortable(),
            _ => Column::new("latency", "Latency")
                .width(px(96.))
                .text_right()
                .sortable(),
        }
    }

    fn perform_sort(
        &mut self,
        col_ix: usize,
        sort: ColumnSort,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) {
        self.sort_by(col_ix, sort);
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        self.cell_text(row_ix, col_ix).unwrap_or_default()
    }

    fn cell_label(&self, row_ix: usize, col_ix: usize, _: &App) -> Option<SharedString> {
        self.cell_text(row_ix, col_ix)
    }
}

struct TableData {
    state: Entity<TableState<MetricsDelegate>>,
    size_ix: usize,
    stripe: bool,
    bordered: bool,
    cell_select: bool,
    region: usize,
    last_event: String,
    _sub: Subscription,
}

fn ensure_table<'a>(
    view: &'a mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
) -> &'a mut TableData {
    if view.data.table.is_none() {
        let state = cx.new(|cx| TableState::new(MetricsDelegate::new(), window, cx));
        let sub = cx.subscribe(&state, |view, state, event: &TableEvent, cx| {
            let label = match *event {
                TableEvent::SelectRow(row) => state
                    .read(cx)
                    .delegate()
                    .rows
                    .get(row)
                    .map(|r| format!("Row {} ({})", r.name, r.region))
                    .unwrap_or_else(|| format!("Row {}", row + 1)),
                TableEvent::DoubleClickedRow(row) => format!("Opened row {}", row + 1),
                TableEvent::SelectColumn(col) => format!("Column {}", col + 1),
                TableEvent::SelectCell(r, c) => format!("Cell ({}, {})", r + 1, c + 1),
                TableEvent::DoubleClickedCell(r, c) => format!("Edited ({}, {})", r + 1, c + 1),
                TableEvent::MoveColumn(from, to) => format!("Moved col {} -> {}", from + 1, to + 1),
                TableEvent::ClearSelection => "Selection cleared".to_owned(),
                _ => "Updated".to_owned(),
            };
            if let Some(tbl) = &mut view.data.table {
                tbl.last_event = label;
            }
            cx.notify();
        });
        view.data.table = Some(TableData {
            state,
            size_ix: 2,
            stripe: true,
            bordered: true,
            cell_select: false,
            region: 0,
            last_event: "Click header to sort".to_owned(),
            _sub: sub,
        });
    }
    view.data.table.as_mut().expect("table state initialized")
}

/// Writes `text` in `tag`. saseon reads a tag by its accessibility label and
/// asserts one in debug builds; Kit reads the text itself.
fn text_tag(tag: Tag, text: impl Into<SharedString>) -> Tag {
    let text = text.into();
    library!(tag.accessibility_label(text.clone()), tag).child(text)
}

fn status_badge(status: &str) -> Tag {
    let tag = match status {
        "Healthy" => Tag::success(),
        "Degraded" => Tag::warning(),
        _ => Tag::secondary(),
    };
    text_tag(tag.outline().xsmall(), status.to_owned())
}

fn render_table(
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    ensure_table(view, window, cx);
    let data = view.data.table.as_ref().expect("table state initialized");
    let state = data.state.clone();
    let size_ix = data.size_ix;
    let (size_label, size_val) = DL_SIZES[size_ix];
    let stripe = data.stripe;
    let bordered = data.bordered;
    let cell_select = data.cell_select;
    let region = data.region;
    let last_event = data.last_event.clone();
    let row_count = state.read(cx).delegate().rows.len();

    let size_row =
        controls_bar().children(DL_SIZES.into_iter().enumerate().map(|(ix, (label, _))| {
            chip_button(
                format!("tbl-size-{ix}"),
                label,
                size_ix == ix,
                cx,
                move |view, window, cx| {
                    ensure_table(view, window, cx).size_ix = ix;
                },
            )
        }));

    let options_row = controls_bar()
        .child(chip_button(
            "tbl-opt-stripe",
            "Striped",
            stripe,
            cx,
            |view, window, cx| {
                let data = ensure_table(view, window, cx);
                data.stripe = !data.stripe;
            },
        ))
        .child(chip_button(
            "tbl-opt-border",
            "Bordered",
            bordered,
            cx,
            |view, window, cx| {
                let data = ensure_table(view, window, cx);
                data.bordered = !data.bordered;
            },
        ))
        .child(chip_button(
            "tbl-opt-cell",
            "Cell select",
            cell_select,
            cx,
            |view, window, cx| {
                let data = ensure_table(view, window, cx);
                data.cell_select = !data.cell_select;
                let on = data.cell_select;
                data.state.update(cx, |s, cx| {
                    s.cell_selectable = on;
                    cx.notify();
                });
            },
        ));

    let filter_row = controls_bar().children(REGIONS.into_iter().enumerate().map(|(ix, name)| {
        chip_button(
            format!("tbl-region-{ix}"),
            name,
            region == ix,
            cx,
            move |view, window, cx| {
                let data = ensure_table(view, window, cx);
                data.region = ix;
                data.state.update(cx, |s, cx| {
                    s.delegate_mut().set_region(ix);
                    cx.notify();
                });
                data.last_event = format!("Filter: {name}");
            },
        )
    }));

    let preview_rows: Vec<MetricRow> = state
        .read(cx)
        .delegate()
        .rows
        .iter()
        .take(4)
        .cloned()
        .collect();
    let avg_ms = if preview_rows.is_empty() {
        0
    } else {
        preview_rows.iter().map(|r| r.latency_ms).sum::<usize>() / preview_rows.len()
    };
    let hover_bg = colors(cx).muted;

    let basic_table = div()
        .id("tbl-basic-scroll")
        .w_full()
        .overflow_x_scrollbar()
        .child(
            Table::new()
                .with_size(size_val)
                .child(
                    TableHeader::new().child(
                        TableRow::new()
                            .child(TableHead::new().child("Node"))
                            .child(TableHead::new().child("Status"))
                            .child(TableHead::new().text_right().child("Latency")),
                    ),
                )
                .child(
                    TableBody::new().children(preview_rows.into_iter().map(|row| {
                        TableRow::new()
                            .hover(move |s| s.bg(hover_bg))
                            .child(TableCell::new().child(row.name))
                            .child(TableCell::new().child(status_badge(row.status)))
                            .child(
                                TableCell::new()
                                    .text_right()
                                    .child(format!("{} ms", row.latency_ms)),
                            )
                    })),
                )
                .child(
                    TableFooter::new().child(
                        TableRow::new()
                            .child(TableCell::new().col_span(2).child("Average"))
                            .child(TableCell::new().text_right().child(format!("{avg_ms} ms"))),
                    ),
                )
                .child(TableCaption::new().child("First four matching nodes.")),
        );

    let data_table = div().w_full().h(px(280.)).child(
        DataTable::new(&state)
            .with_size(size_val)
            .stripe(stripe)
            .bordered(bordered),
    );

    let page = grid
        .page()
        .child(grid.section(
            "Controls",
            [],
            view,
            cx,
            [
                grid.row("Size", size_row),
                grid.row("Data Table", options_row),
                grid.row("Region", filter_row),
            ],
        ))
        .child(grid.section(
            "Table",
            [],
            view,
            cx,
            [div().w_full().py(px(8.)).child(basic_table)],
        ))
        .child(grid.section(
            "Data Table",
            [],
            view,
            cx,
            [div().w_full().py(px(8.)).child(data_table)],
        ));

    let status = format!("{row_count} rows · {size_label} · {last_event}");
    (status, page)
}

// ---------------------------------------------------------------------------
// 7. Scroll
// ---------------------------------------------------------------------------

const PLACEMENTS: [(&str, ScrollbarPlacement); 4] = [
    ("TopLeft", ScrollbarPlacement::TopLeft),
    ("TopRight", ScrollbarPlacement::TopRight),
    ("BottomLeft", ScrollbarPlacement::BottomLeft),
    ("BottomRight", ScrollbarPlacement::BottomRight),
];

struct ScrollData {
    list_handle: UniformListScrollHandle,
    strip_handle: ScrollHandle,
    placement_ix: usize,
    row_count: usize,
    picked_tag: Option<usize>,
    last_action: String,
}

impl Default for ScrollData {
    fn default() -> Self {
        Self {
            list_handle: UniformListScrollHandle::new(),
            strip_handle: ScrollHandle::new(),
            placement_ix: 3,
            row_count: 40,
            picked_tag: None,
            last_action: "Wheel or drag scrollbar".to_owned(),
        }
    }
}

fn render_scroll(view: &mut Comparison, cx: &mut Context<Comparison>, grid: Grid) -> (String, Div) {
    let c = colors(cx);
    let data = &view.data.scroll;
    let placement_ix = data.placement_ix;
    let (placement_name, placement) = PLACEMENTS[placement_ix];
    let row_count = data.row_count;
    let picked_tag = data.picked_tag;
    let last_action = data.last_action.clone();
    let list_handle = data.list_handle.clone();
    let strip_handle = data.strip_handle.clone();

    let jump_row = controls_bar()
        .child(chip_button("scr-top", "Top", false, cx, |view, _, _| {
            view.data
                .scroll
                .list_handle
                .scroll_to_item(0, ScrollStrategy::Top);
            view.data.scroll.last_action = "Scrolled to row 1".to_owned();
        }))
        .child(chip_button("scr-mid", "Middle", false, cx, |view, _, _| {
            let target = view.data.scroll.row_count / 2;
            view.data
                .scroll
                .list_handle
                .scroll_to_item(target, ScrollStrategy::Center);
            view.data.scroll.last_action = format!("Scrolled to row {}", target + 1);
        }))
        .child(chip_button("scr-end", "End", false, cx, |view, _, _| {
            let target = view.data.scroll.row_count.saturating_sub(1);
            view.data
                .scroll
                .list_handle
                .scroll_to_item(target, ScrollStrategy::Bottom);
            view.data.scroll.last_action = format!("Scrolled to row {}", target + 1);
        }))
        .child(chip_button(
            "scr-count-40",
            "40 rows",
            row_count == 40,
            cx,
            |view, _, _| {
                view.data.scroll.row_count = 40;
            },
        ))
        .child(chip_button(
            "scr-count-200",
            "200 rows",
            row_count == 200,
            cx,
            |view, _, _| {
                view.data.scroll.row_count = 200;
            },
        ));

    let placement_row =
        controls_bar().children(PLACEMENTS.into_iter().enumerate().map(|(ix, (name, _))| {
            chip_button(
                format!("scr-place-{ix}"),
                name,
                placement_ix == ix,
                cx,
                move |view, _, _| {
                    view.data.scroll.placement_ix = ix;
                    view.data.scroll.last_action = format!("Placement: {name}");
                },
            )
        }));

    let tracked_area = framed(cx)
        .relative()
        .h(px(180.))
        .child(
            uniform_list("scr-uniform-rows", row_count, move |range, _, cx| {
                let c = colors(cx);
                range
                    .map(|ix| {
                        div()
                            .w(px(560.))
                            .h(px(30.))
                            .px(px(12.))
                            .border_b_1()
                            .border_color(c.border)
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_size(px(12.))
                            .child(format!("Row {} — Tracked scroll viewport", ix + 1))
                            .child(
                                div()
                                    .text_color(c.muted_foreground)
                                    .child(format!("col-end #{}", ix + 1)),
                            )
                    })
                    .collect()
            })
            .with_horizontal_sizing_behavior(ListHorizontalSizingBehavior::Unconstrained)
            .size_full()
            .track_scroll(&list_handle),
        )
        .child(Scrollbar::new(&list_handle).placement(placement));

    let both_axes = framed(cx).h(px(168.)).child(
        div()
            .id("scr-grid-2d")
            .size_full()
            .overflow_scrollbar()
            .child(div().flex().flex_col().children((1..=12).map(|row| {
                div().flex().children((b'A'..=b'J').map(move |col| {
                    div()
                        .w(px(64.))
                        .h(px(28.))
                        .flex_none()
                        .px(px(8.))
                        .border_r_1()
                        .border_b_1()
                        .border_color(c.border)
                        .flex()
                        .items_center()
                        .text_size(px(12.))
                        .child(format!("{}{row}", char::from(col)))
                }))
            }))),
    );

    let nested_strip = framed(cx).h(px(168.)).child(
        div()
            .id("scr-nested-col")
            .size_full()
            .overflow_y_scrollbar()
            .child(
                div()
                    .relative()
                    .h(px(44.))
                    .border_b_1()
                    .border_color(c.border)
                    .child(
                        div()
                            .id("scr-strip-tags")
                            .size_full()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .px(px(10.))
                            .overflow_hidden()
                            .track_scroll(&strip_handle)
                            .children((1..=14).map(|tag| {
                                Button::new(format!("scr-tag-{tag}"))
                                    .xsmall()
                                    .outline()
                                    .selected(picked_tag == Some(tag))
                                    .label(format!("Tag {tag}"))
                                    .on_click(cx.listener(move |view, _, _, cx| {
                                        view.data.scroll.picked_tag = Some(tag);
                                        view.data.scroll.last_action = format!("Picked Tag {tag}");
                                        cx.notify();
                                    }))
                            })),
                    )
                    .child(ScrollableMask::new(Axis::Horizontal, &strip_handle)),
            )
            .children((1..=10).map(|row| {
                div()
                    .h(px(28.))
                    .px(px(12.))
                    .border_b_1()
                    .border_color(c.border)
                    .flex()
                    .items_center()
                    .text_size(px(12.))
                    .child(format!("Vertical item {row}"))
            })),
    );

    let page = grid
        .page()
        .child(grid.section(
            "Controls",
            [],
            view,
            cx,
            [
                grid.row("Scroll", jump_row),
                grid.row("Placement", placement_row),
            ],
        ))
        .child(grid.section(
            "Scrollbar",
            [],
            view,
            cx,
            [div().w_full().py(px(8.)).child(tracked_area)],
        ))
        .child(grid.section(
            "Both Axes",
            [],
            view,
            cx,
            [div().w_full().py(px(8.)).child(both_axes)],
        ))
        .child(grid.section(
            "Nested Mask",
            [],
            view,
            cx,
            [div().w_full().py(px(8.)).child(nested_strip)],
        ));

    let status = format!("{row_count} rows · {placement_name} · {last_action}");
    (status, page)
}

// ---------------------------------------------------------------------------
// 8. Virtual List
// ---------------------------------------------------------------------------

const VL_COUNTS: [(&str, usize); 3] = [("500", 500), ("5,000", 5_000), ("50,000", 50_000)];
const VL_COL_COUNT: usize = 1_000;

struct VirtualListData {
    v_handle: crate::ui::component::VirtualListScrollHandle,
    h_handle: crate::ui::component::VirtualListScrollHandle,
    count_ix: usize,
    variable_height: bool,
    v_sizes: Rc<Vec<crate::ui::Size<Pixels>>>,
    h_sizes: Rc<Vec<crate::ui::Size<Pixels>>>,
    selected_row: Option<usize>,
    selected_col: Option<usize>,
}

fn build_v_sizes(count: usize, variable: bool) -> Rc<Vec<crate::ui::Size<Pixels>>> {
    let sizes = (0..count)
        .map(|ix| {
            let h = if variable {
                match ix % 3 {
                    0 => 28.,
                    1 => 42.,
                    _ => 56.,
                }
            } else {
                32.
            };
            size(px(320.), px(h))
        })
        .collect();
    Rc::new(sizes)
}

impl Default for VirtualListData {
    fn default() -> Self {
        Self {
            v_handle: crate::ui::component::VirtualListScrollHandle::new(),
            h_handle: crate::ui::component::VirtualListScrollHandle::new(),
            count_ix: 1,
            variable_height: false,
            v_sizes: build_v_sizes(VL_COUNTS[1].1, false),
            h_sizes: Rc::new(vec![size(px(76.), px(88.)); VL_COL_COUNT]),
            selected_row: Some(0),
            selected_col: Some(0),
        }
    }
}

fn render_virtual_list(
    view: &mut Comparison,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    let data = &view.data.virtual_list;
    let count_ix = data.count_ix;
    let count = VL_COUNTS[count_ix].1;
    let variable = data.variable_height;
    let v_sizes = data.v_sizes.clone();
    let h_sizes = data.h_sizes.clone();
    let v_handle = data.v_handle.clone();
    let h_handle = data.h_handle.clone();
    let selected_row = data.selected_row;
    let selected_col = data.selected_col;

    let dataset_row = controls_bar()
        .children(
            VL_COUNTS
                .into_iter()
                .enumerate()
                .map(|(ix, (label, total))| {
                    chip_button(
                        format!("vl-count-{ix}"),
                        label,
                        count_ix == ix,
                        cx,
                        move |view, _, _| {
                            let vl = &mut view.data.virtual_list;
                            vl.count_ix = ix;
                            vl.v_sizes = build_v_sizes(total, vl.variable_height);
                            vl.v_handle.scroll_to_item(0, ScrollStrategy::Top);
                        },
                    )
                }),
        )
        .child(chip_button(
            "vl-var-height",
            "Variable height",
            variable,
            cx,
            |view, _, _| {
                let vl = &mut view.data.virtual_list;
                vl.variable_height = !vl.variable_height;
                let total = VL_COUNTS[vl.count_ix].1;
                vl.v_sizes = build_v_sizes(total, vl.variable_height);
            },
        ));

    let jump_row = controls_bar()
        .child(chip_button(
            "vl-row-first",
            "Row 1",
            false,
            cx,
            |view, _, _| {
                view.data.virtual_list.selected_row = Some(0);
                view.data
                    .virtual_list
                    .v_handle
                    .scroll_to_item(0, ScrollStrategy::Top);
            },
        ))
        .child(chip_button(
            "vl-row-mid",
            "Middle",
            false,
            cx,
            |view, _, _| {
                let mid = VL_COUNTS[view.data.virtual_list.count_ix].1 / 2;
                view.data.virtual_list.selected_row = Some(mid);
                view.data
                    .virtual_list
                    .v_handle
                    .scroll_to_item(mid, ScrollStrategy::Center);
            },
        ))
        .child(chip_button(
            "vl-row-last",
            "Last",
            false,
            cx,
            |view, _, _| {
                let last = VL_COUNTS[view.data.virtual_list.count_ix]
                    .1
                    .saturating_sub(1);
                view.data.virtual_list.selected_row = Some(last);
                view.data
                    .virtual_list
                    .v_handle
                    .scroll_to_item(last, ScrollStrategy::Bottom);
            },
        ))
        .child(chip_button(
            "vl-col-mid",
            "Col 500",
            false,
            cx,
            |view, _, _| {
                view.data.virtual_list.selected_col = Some(499);
                view.data
                    .virtual_list
                    .h_handle
                    .scroll_to_item(499, ScrollStrategy::Center);
            },
        ));

    let v_list = framed(cx)
        .relative()
        .h(px(220.))
        .child(
            v_virtual_list(
                cx.entity(),
                "vl-vertical",
                v_sizes,
                move |_view, range, _, cx| {
                    let c = colors(cx);
                    range
                        .map(|ix| {
                            let h = if variable {
                                match ix % 3 {
                                    0 => 28.,
                                    1 => 42.,
                                    _ => 56.,
                                }
                            } else {
                                32.
                            };
                            let active = selected_row == Some(ix);
                            div()
                                .id(("vl-vrow", ix))
                                .h(px(h))
                                .w_full()
                                .px(px(12.))
                                .border_b_1()
                                .border_color(c.border)
                                .when(active, |row| row.bg(c.accent))
                                .flex()
                                .items_center()
                                .justify_between()
                                .text_size(px(12.))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |view, _, _, cx| {
                                        view.data.virtual_list.selected_row = Some(ix);
                                        cx.notify();
                                    }),
                                )
                                .child(format!("Row {}", ix + 1))
                                .child(
                                    div()
                                        .text_color(c.muted_foreground)
                                        .child(format!("{h:.0}px · #{ix:05}")),
                                )
                        })
                        .collect()
                },
            )
            .track_scroll(&v_handle)
            .size_full(),
        )
        .vertical_scrollbar(&v_handle);

    let h_list = framed(cx)
        .relative()
        .h(px(96.))
        .child(
            h_virtual_list(
                cx.entity(),
                "vl-horizontal",
                h_sizes,
                move |_view, range, _, cx| {
                    let c = colors(cx);
                    range
                        .map(|ix| {
                            let active = selected_col == Some(ix);
                            div()
                                .id(("vl-hcol", ix))
                                .w(px(76.))
                                .h_full()
                                .border_r_1()
                                .border_color(c.border)
                                .when(active, |col| col.bg(c.accent))
                                .flex()
                                .flex_col()
                                .items_center()
                                .justify_center()
                                .gap(px(2.))
                                .text_size(px(12.))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |view, _, _, cx| {
                                        view.data.virtual_list.selected_col = Some(ix);
                                        cx.notify();
                                    }),
                                )
                                .child(format!("Col {}", ix + 1))
                                .child(
                                    div()
                                        .text_size(px(10.))
                                        .text_color(c.muted_foreground)
                                        .child(format!("{ix:03}")),
                                )
                        })
                        .collect()
                },
            )
            .track_scroll(&h_handle)
            .size_full(),
        )
        .horizontal_scrollbar(&h_handle);

    let page = grid
        .page()
        .child(grid.section(
            "Controls",
            [],
            view,
            cx,
            [
                grid.row("Dataset", dataset_row),
                grid.row("Scroll", jump_row),
            ],
        ))
        .child(grid.section(
            "Vertical",
            [],
            view,
            cx,
            [div().w_full().py(px(8.)).child(v_list)],
        ))
        .child(grid.section(
            "Horizontal",
            [],
            view,
            cx,
            [div().w_full().py(px(8.)).child(h_list)],
        ));

    let row_text = selected_row.map_or_else(|| "none".to_owned(), |r| format!("#{}", r + 1));
    let col_text = selected_col.map_or_else(|| "none".to_owned(), |c| format!("#{}", c + 1));
    let mode_text = if variable { "variable" } else { "uniform" };
    let status = format!("{count} rows ({mode_text}) · Row {row_text} · Col {col_text}");
    (status, page)
}

// ---------------------------------------------------------------------------
// 9. Searchable List (protocol & delegates powering Select and Combobox)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
struct CatalogItem {
    code: &'static str,
    label: SharedString,
    disabled: bool,
}

impl CatalogItem {
    fn new(code: &'static str, label: &'static str) -> Self {
        Self {
            code,
            label: label.into(),
            disabled: false,
        }
    }

    fn mark_disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
}

impl SearchableListItem for CatalogItem {
    type Value = &'static str;

    fn title(&self) -> SharedString {
        self.label.clone()
    }

    fn value(&self) -> &Self::Value {
        &self.code
    }

    fn matches(&self, query: &str) -> bool {
        let q = query.trim().to_lowercase();
        q.is_empty()
            || self.label.to_lowercase().contains(&q)
            || self.code.to_lowercase().contains(&q)
    }

    fn disabled(&self) -> bool {
        self.disabled
    }
}

/// Custom `SearchableListDelegate` capping multi-selection at 2 items via
/// `is_item_enabled` and `on_will_change`.
struct MaxTwoDelegate {
    items: SearchableVec<CatalogItem>,
    selected_codes: Vec<&'static str>,
}

impl MaxTwoDelegate {
    fn new(items: Vec<CatalogItem>) -> Self {
        Self {
            items: SearchableVec::new(items),
            selected_codes: vec!["rust"],
        }
    }
}

impl SearchableListDelegate for MaxTwoDelegate {
    type Item = CatalogItem;

    fn items_count(&self, section: usize) -> usize {
        self.items.items_count(section)
    }

    fn item(&self, ix: IndexPath) -> Option<&Self::Item> {
        self.items.item(ix)
    }

    fn position<V>(&self, value: &V) -> Option<IndexPath>
    where
        Self::Item: SearchableListItem<Value = V>,
        V: PartialEq,
    {
        self.items.position(value)
    }

    fn perform_search(&mut self, query: &str, window: &mut Window, cx: &mut App) -> Task<()> {
        self.items.perform_search(query, window, cx)
    }

    fn is_item_enabled(&self, _ix: IndexPath, item: &Self::Item, _cx: &App) -> bool {
        if item.disabled() {
            return false;
        }
        self.selected_codes.len() < 2 || self.selected_codes.contains(&item.code)
    }

    fn on_will_change(
        &mut self,
        selection: &mut Vec<(IndexPath, Self::Item)>,
        changes: &[SearchableListChange],
    ) {
        for change in changes {
            match *change {
                SearchableListChange::Deselect { index } => {
                    if let Some(item) = self.items.item(index) {
                        selection.retain(|(_, cur)| cur.code != item.code);
                    }
                }
                SearchableListChange::Select { index } => {
                    if selection.len() < 2
                        && let Some(item) = self.items.item(index)
                        && !item.disabled()
                        && !selection.iter().any(|(_, cur)| cur.code == item.code)
                    {
                        selection.push((index, item.clone()));
                    }
                }
            }
        }
        self.selected_codes = selection.iter().map(|(_, item)| item.code).collect();
    }
}

struct SearchableData {
    grouped_select: Entity<SelectState<SearchableVec<SearchableGroup<CatalogItem>>>>,
    capped_combo: Entity<ComboboxState<MaxTwoDelegate>>,
    direct_query: Entity<InputState>,
    direct_delegate: SearchableVec<CatalogItem>,
    picked_direct: Option<&'static str>,
    last_event: String,
    _subs: Vec<Subscription>,
}

fn grouped_catalog() -> SearchableVec<SearchableGroup<CatalogItem>> {
    SearchableVec::new(vec![
        SearchableGroup::new("Systems").items([
            CatalogItem::new("rust", "Rust"),
            CatalogItem::new("zig", "Zig"),
            CatalogItem::new("cpp", "C++ (archived)").mark_disabled(),
        ]),
        SearchableGroup::new("Web").items([
            CatalogItem::new("ts", "TypeScript"),
            CatalogItem::new("css", "CSS"),
            CatalogItem::new("wasm", "WebAssembly"),
        ]),
    ])
}

fn flat_catalog() -> Vec<CatalogItem> {
    vec![
        CatalogItem::new("rust", "Rust"),
        CatalogItem::new("zig", "Zig"),
        CatalogItem::new("ts", "TypeScript"),
        CatalogItem::new("wasm", "WebAssembly"),
        CatalogItem::new("glsl", "WGSL"),
        CatalogItem::new("sql", "SQL (read-only)").mark_disabled(),
    ]
}

fn ensure_searchable<'a>(
    view: &'a mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
) -> &'a mut SearchableData {
    if view.data.searchable.is_none() {
        let grouped_select = cx.new(|cx| {
            SelectState::new(
                grouped_catalog(),
                Some(IndexPath::default().section(0).row(0)),
                window,
                cx,
            )
            .searchable(true)
        });
        let capped_combo = cx.new(|cx| {
            ComboboxState::new(
                MaxTwoDelegate::new(flat_catalog()),
                vec![IndexPath::default().row(0)],
                window,
                cx,
            )
            .multiple(true)
            .searchable(true)
        });
        let direct_query = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Filter by name or code (e.g. ts, wasm)")
        });

        let sub_select = cx.subscribe(&grouped_select, |view, _, event: &SelectEvent<_>, cx| {
            if let Some(sl) = &mut view.data.searchable {
                let SelectEvent::Confirm(value) = event;
                sl.last_event = match value {
                    Some(code) => format!("Select: {code}"),
                    None => "Select cleared".to_owned(),
                };
                cx.notify();
            }
        });
        let sub_combo = cx.subscribe(&capped_combo, |view, _, event: &ComboboxEvent<_>, cx| {
            if let Some(sl) = &mut view.data.searchable {
                let (prefix, values) = match event {
                    ComboboxEvent::Change(values) => ("Combobox", values),
                    ComboboxEvent::Confirm(values) => ("Confirmed", values),
                };
                sl.last_event = if values.is_empty() {
                    format!("{prefix} cleared")
                } else {
                    format!("{prefix}: {}", values.join(", "))
                };
                cx.notify();
            }
        });
        let sub_query = cx.subscribe_in(
            &direct_query,
            window,
            |view, input, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::Change) {
                    let query = input.read(cx).value();
                    if let Some(sl) = &mut view.data.searchable {
                        // A delegate may search in the background; keep its task running.
                        sl.direct_delegate
                            .perform_search(&query, window, cx)
                            .detach();
                        sl.last_event = if query.is_empty() {
                            "Direct filter cleared".to_owned()
                        } else {
                            format!("Query: {query}")
                        };
                        cx.notify();
                    }
                }
            },
        );

        view.data.searchable = Some(SearchableData {
            grouped_select,
            capped_combo,
            direct_query,
            direct_delegate: SearchableVec::new(flat_catalog()),
            picked_direct: Some("rust"),
            last_event: "Protocol delegates active".to_owned(),
            _subs: vec![sub_select, sub_combo, sub_query],
        });
    }
    view.data
        .searchable
        .as_mut()
        .expect("searchable state initialized")
}

fn render_searchable_list(
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    ensure_searchable(view, window, cx);
    let c = colors(cx);
    let data = view
        .data
        .searchable
        .as_ref()
        .expect("searchable state initialized");
    let grouped_select = data.grouped_select.clone();
    let capped_combo = data.capped_combo.clone();
    let direct_query = data.direct_query.clone();
    let query_text = direct_query.read(cx).value();
    let picked_direct = data.picked_direct;
    let last_event = data.last_event.clone();

    let visible_items: Vec<CatalogItem> = (0..data.direct_delegate.items_count(0))
        .filter_map(|row| {
            data.direct_delegate
                .item(IndexPath::default().row(row))
                .cloned()
        })
        .collect();
    let match_count = visible_items.len();

    let note = div()
        .w_full()
        .p(px(10.))
        .border_1()
        .border_color(c.border)
        .bg(c.muted)
        .text_size(px(12.))
        .text_color(c.muted_foreground)
        .child(
            "No standalone SearchableList view exists in the public API. \
             SearchableListDelegate, SearchableVec, SearchableGroup, and SearchableListChange \
             form the shared search/selection protocol used by Select and Combobox.",
        );

    let grouped_control = div().w_full().max_w(px(280.)).child(
        Select::new(&grouped_select)
            .placeholder("Choose grouped item")
            .highlight_matches(true)
            .cleanable(true),
    );

    let capped_control = div().w_full().max_w(px(280.)).child(
        Combobox::new(&capped_combo)
            .placeholder("Pick up to 2 items")
            .highlight_matches(true)
            .cleanable(true),
    );

    let direct_box = div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .w_full()
        .py(px(8.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .w_full()
                .child(div().flex_1().min_w_0().child(Input::new(&direct_query)))
                .child(icon_action(
                    "sl-clear-direct",
                    IconName::Close,
                    "Clear filter",
                    cx,
                    |view, window, cx| {
                        let data = ensure_searchable(view, window, cx);
                        data.direct_query
                            .update(cx, |input, cx| input.set_value("", window, cx));
                        data.direct_delegate.perform_search("", window, cx).detach();
                        data.last_event = "Direct filter cleared".to_owned();
                    },
                )),
        )
        .child(framed(cx).child(if visible_items.is_empty() {
            div()
                .p(px(12.))
                .text_size(px(12.))
                .text_color(c.muted_foreground)
                .child("No matching items")
                .into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .children(visible_items.into_iter().map(|item| {
                    let code = item.code;
                    let disabled = SearchableListItem::disabled(&item);
                    let chosen = picked_direct == Some(code);
                    let row = Disableable::disabled(
                        ListItem::new(format!("sl-direct-{code}")).selected(chosen),
                        disabled,
                    )
                    .check_icon(IconName::Check)
                    .confirmed(chosen)
                    .py(px(6.))
                    .px(px(10.))
                    .suffix(move |_, cx| {
                        div()
                            .text_size(px(11.))
                            .text_color(colors(cx).muted_foreground)
                            .child(code)
                    })
                    .child(item.render_highlighted(&query_text, window, cx));
                    if disabled {
                        row
                    } else {
                        row.on_click(cx.listener(move |view, _, _, cx| {
                            if let Some(sl) = &mut view.data.searchable {
                                sl.picked_direct = Some(code);
                                sl.last_event = format!("Direct picked: {code}");
                                cx.notify();
                            }
                        }))
                    }
                }))
                .into_any_element()
        }));

    let page = grid
        .page()
        .child(grid.section(
            "Protocol",
            [],
            view,
            cx,
            [div().w_full().py(px(8.)).child(note)],
        ))
        .child(grid.section(
            "Consumers",
            [],
            view,
            cx,
            [
                grid.row("Grouped Select", grouped_control),
                grid.row("Max-2 Combobox", capped_control),
            ],
        ))
        .child(grid.section("Direct Delegate", [], view, cx, [direct_box]));

    let status = format!("{match_count} matches · {last_event}");
    (status, page)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_patches_parse_cleanly() {
        let files = diff_files(0);
        assert_eq!(files.len(), 2);
        assert!(files.iter().any(|f| f.has_changes()));

        let conflict = diff_files(1);
        assert_eq!(conflict.len(), 1);
        assert!(!conflict[0].conflicts().is_empty());
    }

    #[test]
    fn entry_list_delegate_filters_and_appends() {
        let mut flat = EntryListDelegate::new(false);
        assert_eq!(flat.visible_count(), 12);
        flat.apply_filter("grid");
        assert_eq!(flat.visible_count(), 1);
        flat.apply_filter("");
        let added = flat.push_entry();
        assert_eq!(added.as_ref(), "Entry 13");
        assert_eq!(flat.visible_count(), 13);

        let mut sectioned = EntryListDelegate::new(true);
        assert_eq!(sectioned.filtered.len(), 3);
        sectioned.apply_filter("input");
        assert_eq!(sectioned.filtered.len(), 1);
    }

    #[test]
    fn metrics_delegate_filters_and_sorts() {
        let mut delegate = MetricsDelegate::new();
        assert_eq!(delegate.rows.len(), 48);
        delegate.set_region(1);
        assert!(delegate.rows.iter().all(|r| r.region == "North"));
        delegate.sort_by(3, ColumnSort::Descending);
        assert!(
            delegate
                .rows
                .windows(2)
                .all(|pair| pair[0].latency_ms >= pair[1].latency_ms)
        );
    }

    #[test]
    fn max_two_delegate_enforces_cap_and_disabled() {
        let mut delegate = MaxTwoDelegate::new(flat_catalog());
        let first = IndexPath::default().row(0);
        let second = IndexPath::default().row(1);
        let third = IndexPath::default().row(2);
        let disabled = IndexPath::default().row(5);

        let mut selection = vec![(first, delegate.item(first).unwrap().clone())];
        delegate.on_will_change(
            &mut selection,
            &[
                SearchableListChange::Select { index: second },
                SearchableListChange::Select { index: third },
                SearchableListChange::Select { index: disabled },
            ],
        );
        assert_eq!(selection.len(), 2);
        assert_eq!(delegate.selected_codes, vec!["rust", "zig"]);

        delegate.on_will_change(
            &mut selection,
            &[
                SearchableListChange::Deselect { index: first },
                SearchableListChange::Select { index: third },
            ],
        );
        assert_eq!(delegate.selected_codes, vec!["zig", "ts"]);
    }

    #[test]
    fn catalog_item_matches_title_and_code() {
        let item = CatalogItem::new("wasm", "WebAssembly");
        assert!(item.matches("wasm"));
        assert!(item.matches("assem"));
        assert!(!item.matches("rust"));
    }

    #[test]
    fn virtual_list_sizes_switch_uniform_and_variable() {
        let uniform = build_v_sizes(6, false);
        assert!(uniform.iter().all(|s| s.height == px(32.)));
        let variable = build_v_sizes(6, true);
        assert_eq!(variable[0].height, px(28.));
        assert_eq!(variable[1].height, px(42.));
        assert_eq!(variable[2].height, px(56.));
    }
}
