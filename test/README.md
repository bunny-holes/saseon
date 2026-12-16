# saseon-test

Tests that keep text instead of pictures, for GPUI views: colour and contrast tables, the accessibility tree, the boxes
of named elements, and the scene drawn with no GPU and no window (each quad, path, icon and run of text with its place
and colour). They are kept with [insta](https://insta.rs), so a change of look shows as a diff a reviewer can read.

[saseon](https://saseon.xiyo.dev) re-exports what an app needs as `saseon::test` with its `test-support` feature.

Licensed under MIT or Apache-2.0, at your option.
