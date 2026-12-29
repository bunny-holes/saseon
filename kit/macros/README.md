# saseon-kit-macros

Applications depend on [saseon](https://saseon.xiyo.dev) and use its root, prelude and `plot::IntoPlot`.

The [GPUI 0.3.0 macros](https://github.com/zed-industries/gpui/tree/v0.3.0/crates/gpui_macros/src)
emit paths to `::gpui`. [GPUI Kit 1.2](https://github.com/longbridge/gpui-kit/blob/v1.2.0/crates/kit/src/lib.rs)
uses macros that look up the package `gpui-kit`. Here the same operations generate paths through the name Cargo
gives `saseon`, including a renamed dependency. Caller expressions, attributes and strings pass through unchanged.

The GPUI ports live under `src/gpui/`. The `IntoPlot` derive comes from GPUI Kit. Each source file records
its origin. The downstream tests in `gallery/tests/facade.rs` exercise these macros without a GPUI alias.

Licensed under Apache-2.0.
