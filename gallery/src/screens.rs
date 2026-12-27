//! Whole screens as a product has them, each made of saseon's parts alone: what the gallery's Screens page holds, and
//! what is drawn alone at `?screen=desk` or, on a desktop, with `SASEON_SCREEN`.

mod desk;

use gpui::{AnyView, App, AppContext as _};

/// A screen, by the name an address takes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Screen {
    /// Computers that share one keyboard and one pointer.
    Desk,
}

impl Screen {
    /// Every screen, in the order of the page.
    pub(crate) const ALL: [Self; 1] = [Self::Desk];

    /// Its name in an address and in `SASEON_SCREEN`.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Desk => "desk",
        }
    }

    /// The screen of that name.
    pub(crate) fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|screen| screen.name() == name)
    }

    /// The screen itself, as it is when it is opened.
    pub(crate) fn view(self, cx: &mut App) -> AnyView {
        match self {
            Self::Desk => cx.new(|_| desk::Desk::new()).into(),
        }
    }
}
