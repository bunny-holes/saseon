# saseon-assets

[saseon](https://saseon.xiyo.dev)'s fonts and icons compiled in, so an app reads nothing from disk: the fonts its steps of
text are set in (its own Saseon Stencil, Inter Tight, JetBrains Mono and Chakra Petch), the line language's own glyphs
(`IconName`), and `Assets`, the GPUI asset source that holds them, with an app's own standing behind it
(`Assets::with`).

`IconName` names GPUI Kit 1.0's whole catalog. The glyphs saseon has not drawn are Lucide 1.43.0's, their lines in the
line's stroke, and an app holds them only when it asks: `AllAssets` holds every one, `icon_assets!(Extra, [Coffee])`
those it names.

Code under MIT or Apache-2.0, at your option; the fonts under the SIL Open Font License 1.1, each with its authors'
notice; Lucide's glyphs under the ISC licence, and those Lucide took from Feather under MIT (`LICENSE-LUCIDE`).
