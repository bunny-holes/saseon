//! The fonts and icons compiled into the library, so an app that uses it reads nothing from disk: the crate
//! `saseon-assets`, re-exported here.

pub use saseon_assets::{
    AllAssets, Assets, IconName, IconNamed, StaticIcon, WithAssets, fonts, icon_assets,
};

#[cfg(test)]
mod tests {
    use crate::theme::{DISPLAY, MONO, SANS, STENCIL};

    #[test]
    fn the_steps_ask_for_the_families_the_fonts_carry() {
        assert_eq!(
            [STENCIL, DISPLAY, SANS, MONO],
            [
                saseon_assets::fonts::STENCIL,
                saseon_assets::fonts::DISPLAY,
                saseon_assets::fonts::SANS,
                saseon_assets::fonts::MONO
            ]
        );
    }
}
