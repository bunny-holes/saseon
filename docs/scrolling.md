# Scrolling and virtualisation across GPUI, GPUI Kit and saseon

Reviewed 2026-12-29. Start here before filing an upstream issue. The gallery is a use case for the two libraries.
A slow gallery page alone does not establish a defect in either one.

## What each layer already provides

| Need | Existing entry point | What the caller supplies |
| --- | --- | --- |
| A short page of arbitrary children | GPUI `div().overflow_y_scroll()` | A normal element tree. Clipping alone does not avoid building all children. |
| Rows of one height | GPUI `uniform_list` | The item count and a range renderer. |
| Known, possibly different sizes on either axis | GPUI Kit `v_virtual_list` and `h_virtual_list`, [re-exported by saseon](../src/virtual_list.rs) | A vector of item sizes and a range renderer. Kit prepares up to one additional item after the visible range. |
| Heights discovered during layout | GPUI `list` and `saseon::ListState` | A persistent state, count, alignment, pixel overdraw and item renderer. This state differs from `saseon::list::ListState`, which serves Kit's delegate API. |
| Initial scroll extent | GPUI `measure_all()` or `with_uniform_item_height()` | Choose between up-front measurement and an estimate that real measurements replace. |
| Changing heights | GPUI `remeasure_items(range)`, `remeasure()`, `set_item_measurement_readiness()` | Identify changed rows or invalidate the full layout. When provisional content becomes ready, request a frame. |
| Keyboard focus and durable state | GPUI `splice_focusable` and app-owned entities | Associate focus handles with rows. Keep input and selection state outside transient elements. |
| Repeated chart entry | Kit `PlotAppearScope`, exposed as `saseon::plot::PlotAppearScope` | Keep the scope mounted around the list and use stable plot identities and generations. It remembers completed appearances. |
| Scroll to a named section | [saseon `SmoothScrollHandle`](../src/scroll/smooth.rs) | A tracked scroll area and a child index or pixel offset. The gallery uses the target to mark the sidebar during a glide. |

**Measurement, painting and animation have separate lifetimes.** GPUI's pixel overdraw measures neighbouring rows. A
row measured outside the viewport need not enter the paint list. Increasing overdraw cannot guarantee that a chart's
first animation finishes before it becomes visible.

## GPUI upstream

| Status | Case | Reproduction and acceptance check |
| --- | --- | --- |
| Track [#903](https://github.com/zed-industries/gpui/issues/903) and [PR #909](https://github.com/zed-industries/gpui/pull/909), both open at review | Previously measured rows grow above the viewport | Grow rows above the anchor, then scroll up by 60 px. Compare the anchor's screen displacement with the input. Repeat downwards. Watch layout work per frame when evaluating the proposed fix. |
| Track [#958](https://github.com/zed-industries/gpui/issues/958) and [PR #1026](https://github.com/zed-industries/gpui/pull/1026), both open at review | A large scroll crosses the measured range | Start with unmeasured variable-height rows and no height hint. Send one delta larger than the measured region. Check that the list consumes the remaining distance or reaches the actual end. |
| Documentation proposal | Explain the boundary between overdraw and paint | Instrument the item factory, layout and paint separately. Scroll both ways with zero and one viewport of overdraw. Document which callbacks may be skipped for an already measured row. |

These reports concern GPUI `list`. The gallery currently uses a scrollable `div`, so its timings are independent of
these reports. Recheck issue status and reproduce on the target revision before commenting.

## GPUI Kit upstream

| Status | Case | Reproduction and acceptance check |
| --- | --- | --- |
| API proposal | Configurable preparation before and after the viewport in `VirtualList` | Use alternating short and tall rows and reverse direction at a row boundary. Compare the requested range with zero, default and explicit margins on both axes. Preserve the current default and clamp to the list ends. See [merged PR #4743](https://github.com/longbridge/gpui-kit/pull/4743). |
| Example proposal | Show how to choose between known sizes and measured heights | Build a mixed list with wrapping labels, a collapsible section and delayed content. Resize it and expand a row above the viewport. Demonstrate the existing GPUI route for unknown heights before proposing another container. |
| Already supported | Charts replay after remount | [Merged PR #3308](https://github.com/longbridge/gpui-kit/pull/3308) provides `PlotAppearScope`. Check a completed plot, an interrupted animation and a changed generation separately. Only a completed plot with matching identity and generation should skip replay. |

## saseon gallery

The [library](../gallery/src/gallery/library.rs) measures the page initially. During a scroll it substitutes equal-height
space for distant, untouched sections. It keeps sections that received pointer presses or key events, restores the full
tree after 100 ms at rest and bypasses this shortcut for active accessibility or keyboard navigation. The current buffer
is `GAP` (24 px) on each side. The [chart examples](../gallery/src/parts/chart.rs) use the default appearance motion.

1. **Chart entry, open.** In Data, approach Chart from both directions, scroll away and return. Test first entry,
   interrupted entry and completed entry separately. Try a persistent `PlotAppearScope` for replay. Compare 24 px
   against half a viewport on either side. If the first frame must show complete data, evaluate `.appear(false)` for
   library rows only. Preserve motion in the standalone demo. No larger buffer has been validated yet.
2. **Variable-height migration, open.** Prototype GPUI `list` with one section per item. Check sidebar jumps,
   changing width, dynamic heights, focus, screen reader order and restoration of edited state. Compare initial cost
   and steady scrolling with the current path before adding any public API.
3. **Regression checks, local.** Keep the page extent stable during a scroll, including after a direction change.
   Run `cargo xtask verify`. The test `scrolling_skips_unseen_examples_without_moving_the_page` covers the
   gallery shortcut. Recheck the accessibility tree, layout boxes and scenes when changing the container.

### Measurement notes

Run `SASEON_GROUP=data SASEON_FPS=1 cargo xtask dev` on macOS. Scroll steadily in the main pane and repeat with
`navigation` and `actions`. Toggle the footer with Cmd+Shift+F (Ctrl+Shift+F on Windows and Linux).
The [meter](../gallery/src/frame.rs) observes render starts. Idle input gaps, system load and display rate affect it.

Local development builds on a 120 Hz Mac, two runs per group. Each run discarded 12 warm-up intervals and measured
240 intervals. A temporary driver moved the scroll offset from top to bottom and back in 60 steps per cycle,
requesting a redraw at each step. The command above enables manual inspection. It does not install the driver.

| Group | Baseline FPS, runs 1 / 2 | Optimised FPS, runs 1 / 2 | Intervals over 12.5 ms, before → after, out of 480 |
| --- | --- | --- | --- |
| Navigation | 98.2 / 97.4 | 119.5 / 119.0 | 18 → 3 |
| Actions | 89.5 / 89.8 | 119.5 / 119.6 | 40 → 3 |
| Data | 34.7 / 34.1 | 119.0 / 119.7 | 480 → 4 |

The comparison includes both the gallery shortcut and development-profile optimisation of GPUI and Taffy.
It does not establish GPU presentation rate, trackpad latency, release performance or upstream library performance.

## Source revisions

- [Workspace pins](../Cargo.toml) and [lockfile](../Cargo.lock). GPUI 0.3.0 uses the [patched list implementation](https://github.com/XIYO/gpui/blob/11050f9d3ca78c66b332d707cfaf174dc36074e1/crates/gpui/src/elements/list.rs).
- GPUI Kit 1.1.0 as shipped in `gpui-base` — [range selection](https://github.com/longbridge/gpui-kit/blob/69b14e8f8481e4e675b179c38dfff33e29b304f5/crates/base/src/virtual_list.rs#L424-L458) and [plot appearance](https://github.com/longbridge/gpui-kit/blob/69b14e8f8481e4e675b179c38dfff33e29b304f5/crates/base/src/plot/appear.rs#L92-L120).
- Upstream snapshots checked at review — [GPUI list layout](https://github.com/zed-industries/gpui/blob/65540dc32469966a7504550f8c730b05b355ec56/crates/gpui/src/elements/list.rs#L1122-L1173) and [Kit virtual list](https://github.com/longbridge/gpui-kit/blob/eae3928698d937028e0381ecbd82964880ad108a/crates/base/src/virtual_list.rs#L424-L458).
