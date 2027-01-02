//! The steps of text: a font, a size, a line height and a weight for each use, so an app names what a line is and never
//! sets a size.
//!
//! A font has one job. A place or a measure is set in saseon's own lettering ([`STENCIL`]), a thing's name in
//! [`DISPLAY`], a sentence in [`SANS`] and a fact in [`MONO`].

use std::cell::RefCell;

use gpui::SharedString;

/// The font of a place and of a measure: saseon's own lettering, cut as a stencil is, whose figures are all one width.
/// It has the capitals of the languages written in Latin letters, which small letters show, the figures and the marks
/// beside them. A letter it lacks, Korean among them, is set in the system's font as bold as it is. It is never set
/// under 20px, where its cuts close.
pub const STENCIL: &str = "Saseon Stencil";

/// The font of names.
pub const DISPLAY: &str = "Chakra Petch";

/// The font of sentences: the words a window and its controls say.
pub const SANS: &str = "Inter Tight";

/// The font of facts: an address, a value, a unit, the small upper-case lines under a name.
pub const MONO: &str = "JetBrains Mono";

thread_local! {
    /// The faces of sentences and of facts that the app chose, for everything drawn on this thread, the app's own.
    static CHOSEN: RefCell<[SharedString; 2]> = const {
        RefCell::new([SharedString::new_static(SANS), SharedString::new_static(MONO)])
    };
}

/// The face sentences are set in now: [`SANS`], or the one
/// [`Theme::set_typography`](crate::theme::Theme::set_typography) was given.
pub fn sans() -> SharedString {
    CHOSEN.with_borrow(|[sans, _]| sans.clone())
}

/// The face facts are set in now: [`MONO`], or the one
/// [`Theme::set_typography`](crate::theme::Theme::set_typography) was given.
pub fn mono() -> SharedString {
    CHOSEN.with_borrow(|[_, mono]| mono.clone())
}

pub(super) fn choose(sans: SharedString, mono: SharedString) {
    CHOSEN.set([sans, mono]);
}

/// A named step of text: its font, size, weight and line height. saseon's `ThemeStyled::step` sets one on any element;
/// its colour is a [`Tone`](crate::theme::Tone).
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
    /// 18px on 24px in the display face: the name of a thing among others, such as a device in a list.
    Name,
    /// 26px on 34px in the display face: the name of what is on the screen.
    Heading,
    /// 36px on 44px in the display face: the name of the one thing a panel is about.
    Banner,
    /// 40px on 40px in saseon's lettering: a measure read from across a room, such as a latency or a code.
    Figure,
    /// 50px on 56px in saseon's lettering: the name of a place, such as a screen.
    Sign,
    /// 12px on 16px in the mono face: an address, a unit, a line of facts.
    Mono,
    /// 14px on 20px in the mono face, medium: a fact that is looked for, such as a value beside its label.
    Value,
}

impl Step {
    /// Every step, a font at a time, each from its smallest.
    pub const ALL: [Self; 13] = [
        Self::Small,
        Self::Label,
        Self::Body,
        Self::Strong,
        Self::Lead,
        Self::Title,
        Self::Name,
        Self::Heading,
        Self::Banner,
        Self::Figure,
        Self::Sign,
        Self::Mono,
        Self::Value,
    ];

    /// The step's name, as the web writes it (`step-sign`).
    pub const fn name(self) -> &'static str {
        match self {
            Self::Small => "small",
            Self::Label => "label",
            Self::Body => "body",
            Self::Strong => "strong",
            Self::Lead => "lead",
            Self::Title => "title",
            Self::Name => "name",
            Self::Heading => "heading",
            Self::Banner => "banner",
            Self::Figure => "figure",
            Self::Sign => "sign",
            Self::Mono => "mono",
            Self::Value => "value",
        }
    }

    /// The step's font family, where the app chose no other ([`Self::font`] has the one it is set in).
    pub const fn family(self) -> &'static str {
        match self {
            Self::Small | Self::Label | Self::Body | Self::Strong | Self::Lead | Self::Title => {
                SANS
            }
            Self::Name | Self::Heading | Self::Banner => DISPLAY,
            Self::Figure | Self::Sign => STENCIL,
            Self::Mono | Self::Value => MONO,
        }
    }

    /// The size of its letters in pixels. A capital of [`STENCIL`] is seven tenths of it, so in both its steps it is a
    /// whole number of pixels tall.
    pub const fn size(self) -> f32 {
        match self {
            Self::Small | Self::Label | Self::Mono => 12.,
            Self::Body | Self::Strong | Self::Value => 14.,
            Self::Lead => 16.,
            Self::Title | Self::Name => 18.,
            Self::Heading => 26.,
            Self::Banner => 36.,
            Self::Figure => 40.,
            Self::Sign => 50.,
        }
    }

    /// The height of its lines in pixels.
    pub const fn line_height(self) -> f32 {
        match self {
            Self::Small | Self::Label | Self::Mono => 16.,
            Self::Body | Self::Strong | Self::Value => 20.,
            Self::Lead | Self::Title | Self::Name => 24.,
            Self::Heading => 34.,
            Self::Figure => 40.,
            Self::Banner => 44.,
            Self::Sign => 56.,
        }
    }

    /// Its weight as CSS writes it: 400 regular, 500 medium, 600 semibold, 700 bold.
    pub const fn weight(self) -> u16 {
        match self {
            Self::Small | Self::Body | Self::Mono => 400,
            Self::Lead | Self::Value => 500,
            Self::Label
            | Self::Strong
            | Self::Title
            | Self::Name
            | Self::Heading
            | Self::Banner => 600,
            Self::Figure | Self::Sign => 700,
        }
    }

    /// The family, the size and the line height in pixels, and the weight of the step, as GPUI takes them.
    pub fn font(self) -> (SharedString, f32, f32, gpui::FontWeight) {
        let family = match self.family() {
            SANS => sans(),
            MONO => mono(),
            family => family.into(),
        };
        (
            family,
            self.size(),
            self.line_height(),
            gpui::FontWeight(f32::from(self.weight())),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sentences and facts take the faces the app chose, and names and places keep saseon's.
    #[gpui::test]
    fn the_steps_follow_the_apps_faces(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            crate::init(cx);
            assert_eq!((sans(), mono()), (SANS.into(), MONO.into()));
            let mut faces = crate::theme::TypographyTokens::default();
            faces.sans = "Pretendard".into();
            faces.mono = "Menlo".into();
            crate::Theme::set_typography(faces, cx);
        });
        assert_eq!(Step::Body.font().0, "Pretendard");
        assert_eq!(Step::Value.font().0, "Menlo");
        assert_eq!(Step::Name.font().0, DISPLAY);
        assert_eq!(Step::Figure.font().0, STENCIL);
    }

    #[test]
    fn the_steps_of_a_font_grow_from_the_smallest() {
        for pair in Step::ALL.windows(2) {
            assert!(
                pair[0].family() != pair[1].family() || pair[0].size() <= pair[1].size(),
                "{pair:?}"
            );
        }
    }

    #[test]
    fn the_lettering_is_large_enough_for_its_cuts_and_a_whole_number_of_pixels_tall() {
        let set_in = Step::ALL
            .into_iter()
            .filter(|step| step.family() == STENCIL);
        for step in set_in {
            let capital = step.size() * 0.7;
            assert!(
                step.size() >= 20. && (capital - capital.round()).abs() < 1e-3,
                "{step:?}: a capital is {capital}px"
            );
        }
    }
}
