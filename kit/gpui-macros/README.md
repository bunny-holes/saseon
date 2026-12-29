# saseon-gpui-macros

[saseon](https://github.com/bunny-holes/saseon) re-exports the GPUI derives, actions, style helpers,
test attributes and benchmarks at its root. Applications only declare `saseon`.

[GPUI 0.3.0](https://github.com/zed-industries/gpui/tree/v0.3.0/crates/gpui_macros/src)
generates references to `::gpui`. [GPUI Kit 1.2.0](https://github.com/longbridge/gpui-kit/blob/v1.2.0/Cargo.toml#L73-L82)
pins a separate macro snapshot that looks up `gpui-kit`. Here the generated references resolve through
the caller's Cargo name for `saseon`. Expressions, attributes and strings supplied by the caller stay intact.

The initial macro package version is `0.3.0`. Each source under `src/gpui/` records the upstream revision
and local edits. When these macros change, bump this package's version and its exact dependency pin in
the workspace together. The Saseon release version is independent. Use `cargo xtask publish-gpui-macros --dry-run`
to check packaging and `cargo xtask publish-gpui-macros` for an approved snapshot release.

Licensed under Apache-2.0.
