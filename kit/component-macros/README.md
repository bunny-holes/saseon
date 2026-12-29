# saseon-component-macros

The component layer of [saseon](https://github.com/bunny-holes/saseon) provides
`saseon::component::icon_named!` and, with `chart`, `saseon::component::plot::IntoPlot`.
Applications declare `saseon` and can rename it in Cargo. This package follows the Saseon release version.

Given an application file `art/arrow-right.svg`, this declaration generates `MyIcon::ArrowRight` and
its `IconNamed` implementation. The application supplies the SVG at `icons/arrow-right.svg` and chooses
how the icon renders.

```rust
saseon::component::icon_named!(MyIcon, "art", [Debug, Copy]);

impl saseon::RenderOnce for MyIcon {
    fn render(self, _: &mut saseon::Window, _: &mut saseon::App) -> impl saseon::IntoElement {
        saseon::component::Icon::new(self)
    }
}
```

The directory is relative to the caller's manifest. Pass `"$MY_ICONS"` for a directory supplied by
a build-time environment variable. Nested directories are skipped. A leading digit gets an `Icon`
prefix, so `24-hour.svg` gives `Icon24Hour`. The macro always derives `Clone` and `IntoElement`.
When the inventory changes, have the application's build script emit `cargo::rerun-if-changed=art`.

Adapted from [GPUI Kit 1.2.0](https://github.com/longbridge/gpui-kit/tree/v1.2.0/crates/component-macros).
Licensed under Apache-2.0.
