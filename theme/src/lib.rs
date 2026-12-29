//! saseon's colours and steps, the only place they are made: [Skeleton](https://www.skeleton.dev)'s colour system as
//! it is, in OKLCH.
//!
//! - A [`Scheme`] is Skeleton's theme: for each of seven [`Role`]s a [`Palette`] of eleven [`Shade`]s and the colour
//!   text takes on each. The schemes saseon gives are few and named after lines ([`Scheme::SASEON`], the default,
//!   [`Scheme::SILSEON`], [`Scheme::GWANGSEON`]); an app makes its own with [`Scheme::new`] from palettes of its own or
//!   from [`palettes`]. `web/themes/` writes saseon's in the same numbers, and a test fails when the two differ.
//! - A [`Token`] is a colour every part draws with, named by what it does, and its [`Pairing`] says which shade it takes
//!   in light and in dark, the way `web/line.css` pairs it, so light and dark are two looks ([`ThemeMode`]) of one
//!   scheme, not two schemes. [`Tone`] and [`Fill`] name a line and a box by what they say.
//! - [`Space`] is the scale of gaps and paddings, [`Step`] the steps of text, and [`Chamfer`], [`Stroke`], [`Dot`],
//!   [`Pace`] and [`Fade`] the steps of form: how deep a corner is cut, how thick a line is, how large a dot is, how long
//!   a change takes and how much a thing that is not now keeps of itself.
//! - [`kit`] writes a scheme as a GPUI Kit theme, for an app drawn with Kit's parts.
//!
//! With the `gpui` feature, on by default, the tokens are GPUI colours: [`Theme`] is one scheme's tokens in one look,
//! set as the app's global and read with [`ActiveTheme`] (`cx.theme()`), and set again as the system's look changes
//! ([`Theme::sync_system_appearance`]). Without it the crate is the numbers alone.
//!
//! saseon re-exports all of it where an app reads it: `saseon::theme`, `saseon::space`, `saseon::text::Step`,
//! `saseon::draw` (the steps of form) and `saseon::motion::Pace`.

#![forbid(unsafe_code)]

mod color;
mod form;
pub mod kit;
#[cfg(feature = "gpui")]
mod notification;
pub mod palettes;
mod scheme;
#[cfg(feature = "shadcn")]
pub mod shadcn;
pub mod space;
mod step;
#[cfg(feature = "gpui")]
mod theme;
mod token;
mod tone;

pub use color::{Oklch, oklch};
pub use form::{Chamfer, Dot, Fade, Hatch, Lift, Pace, Stroke};
#[cfg(feature = "gpui")]
pub use notification::{NotificationDelivery, NotificationSettings};
pub use scheme::{Palette, Role, Scheme, Shade};
pub use space::Space;
pub use step::{DISPLAY, MONO, SANS, STENCIL, Step};
#[cfg(feature = "gpui")]
pub use theme::{ActiveTheme, Danger, Theme};
pub use token::{Pairing, ThemeMode, Token};
pub use tone::{Fill, Tone};

#[cfg(test)]
mod tests;
