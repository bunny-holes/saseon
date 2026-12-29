//! Shimmering text: words with a highlight sweeping across them while something loads, such as "Thinking…".
//!
//! GPUI Kit's, taken into `saseon-kit`: a [`ShimmerText`] takes its font, size and colour from where it stands, and
//! lays the page's ground (in a light look) or ink (in a dark one) over its glyphs in a soft band that sweeps across
//! every two seconds; a [`ShimmerStyle`] changes the timing, the band's width ([`ShimmerSpread`]), its way and colour.
//! While the system reduces motion the words stand still.
//!
//! ```
//! use saseon::{IntoElement, Styled as _};
//! use saseon::shimmer::ShimmerText;
//! use saseon::styled::ThemeStyled as _;
//! use saseon::text::Step;
//!
//! fn thinking() -> impl IntoElement {
//!     ShimmerText::new("Thinking…").step(Step::Body)
//! }
//! # let _ = thinking;
//! ```

pub use saseon_kit::shimmer::{ShimmerSpread, ShimmerStyle, ShimmerText};

#[cfg(test)]
mod tests {
    use gpui::{
        Context, InteractiveElement as _, IntoElement, ParentElement as _, Render, Styled as _,
        Window, div, px,
    };

    use super::ShimmerText;
    use crate::{ActiveTheme as _, styled::ThemeStyled as _, text::Step};

    struct Loading;

    impl Render for Loading {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = cx.theme();
            div().size_full().p(px(8.)).bg(theme.panel()).child(
                div()
                    .debug_selector(|| "words".into())
                    .text_color(theme.muted())
                    .step(Step::Body)
                    .child(ShimmerText::new("Thinking…")),
            )
        }
    }

    crate::test::states!(|_, _| Loading, (200., 40.), ["words"]);
}
