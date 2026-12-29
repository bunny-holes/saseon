//! The colours the strip under the header offers: every scheme saseon gives, by what its signal looks like.

use saseon::theme::Scheme;

/// What each scheme's signal is called, in the order of [`Scheme::ALL`].
const NAMES: [&str; 6] = ["Apricot", "Orange", "Coral", "Green", "Blue", "Amber"];

/// Each colour by its name, the default first.
pub(crate) fn all() -> [(&'static str, &'static Scheme); 6] {
    let mut at = 0;
    Scheme::ALL.map(|scheme| {
        at += 1;
        (NAMES[at - 1], scheme)
    })
}
