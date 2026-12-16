# saseon-theme

[saseon](https://saseon.xiyo.dev)'s colours and steps: [Skeleton](https://www.skeleton.dev)'s colour system in OKLCH (a
`Scheme` of seven roles, each eleven shades with the colour text takes on it), the light and dark tokens a `Theme`
pairs from one scheme, the steps of space and of text, and the font families. GPUI's side (`Hsla`, the global theme)
is behind the default `gpui` feature; without it the crate is plain numbers, for a build script or another toolkit.

```rust
use saseon_theme::{Scheme, Theme, ThemeMode, palettes};

static MINE: Scheme = Scheme::new("mine", palettes::BLUE, palettes::COOL_GREY).success(palettes::EMERALD);
let theme = Theme::new(&MINE, ThemeMode::Dark);
```

The same numbers are in the web line language (`npm i saseon`); a test keeps the two equal.

Licensed under MIT or Apache-2.0, at your option.
