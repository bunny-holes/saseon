# saseon-gpui

[GPUI](https://github.com/zed-industries/gpui) as [saseon](https://saseon.xiyo.dev) pins it. An app depends on it under
the name `gpui`, so it writes no GPUI version of its own and moves when saseon does:

```toml
[dependencies]
saseon = "0.6"
gpui = { package = "saseon-gpui", version = "0.6" }
```

GPUI's macros write `::gpui`, which is why the crate is taken under that name. The platform comes from
`saseon::platform`. See saseon's README for the patches GPUI 0.3.0 wants.

Licensed under MIT or Apache-2.0, at your option.
