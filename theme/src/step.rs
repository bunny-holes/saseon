//! The steps of text: a font, a size, a line height and a weight for each use, so an app names what a line is and never
//! sets a size.

/// The font of names and titles.
pub const DISPLAY: &str = "Chakra Petch";

/// The font of the words a control says: option titles.
pub const SANS: &str = "Inter Tight";

/// The font of the small upper-case lines under a name.
pub const MONO: &str = "JetBrains Mono";

/// A named step of text: its font, size, weight and line height. saseon's `ThemeStyled::step` sets one on any element;
/// its colour is a [`Tone`](crate::Tone).
#[non_exhaustive]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Step {
    /// 12px on 16px, regular: notes and details under a line.
    Small,
    /// 12px on 16px, semibold: a field's name, a chip, a short label.
    Label,
    /// 14px on 20px, regular: what a window says.
    Body,
    /// 14px on 20px, semibold: a name in a list, a word that matters.
    Strong,
    /// 16px on 24px, medium: the first line of a box.
    Lead,
    /// 18px on 24px, semibold: the title of a section or a dialog.
    Title,
    /// 26px on 34px in the display face: the name of a screen.
    Heading,
    /// 34px on 40px in the display face: a figure read from afar, such as a code.
    Figure,
    /// 12px on 16px in the mono face: a value, an address, a line of facts.
    Mono,
}

impl Step {
    /// Every step, from the smallest.
    pub const ALL: [Self; 9] = [
        Self::Small,
        Self::Label,
        Self::Body,
        Self::Strong,
        Self::Lead,
        Self::Title,
        Self::Heading,
        Self::Figure,
        Self::Mono,
    ];

    /// The step's font family.
    pub const fn family(self) -> &'static str {
        match self {
            Self::Small | Self::Label | Self::Body | Self::Strong | Self::Lead | Self::Title => {
                SANS
            }
            Self::Heading | Self::Figure => DISPLAY,
            Self::Mono => MONO,
        }
    }

    /// The size of its letters in pixels.
    pub const fn size(self) -> f32 {
        match self {
            Self::Small | Self::Label | Self::Mono => 12.,
            Self::Body | Self::Strong => 14.,
            Self::Lead => 16.,
            Self::Title => 18.,
            Self::Heading => 26.,
            Self::Figure => 34.,
        }
    }

    /// The height of its lines in pixels.
    pub const fn line_height(self) -> f32 {
        match self {
            Self::Small | Self::Label | Self::Mono => 16.,
            Self::Body | Self::Strong => 20.,
            Self::Lead | Self::Title => 24.,
            Self::Heading => 34.,
            Self::Figure => 40.,
        }
    }

    /// Its weight as CSS writes it: 400 regular, 500 medium, 600 semibold.
    pub const fn weight(self) -> u16 {
        match self {
            Self::Small | Self::Body | Self::Mono => 400,
            Self::Lead => 500,
            Self::Label | Self::Strong | Self::Title | Self::Heading | Self::Figure => 600,
        }
    }

    /// The family, the size and the line height in pixels, and the weight of the step, as GPUI takes them.
    #[cfg(feature = "gpui")]
    pub fn font(self) -> (&'static str, f32, f32, gpui::FontWeight) {
        (
            self.family(),
            self.size(),
            self.line_height(),
            gpui::FontWeight(f32::from(self.weight())),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_steps_grow_from_the_smallest() {
        let sizes = Step::ALL.map(Step::size);
        assert!(sizes[..8].windows(2).all(|pair| pair[0] <= pair[1]));
    }
}
