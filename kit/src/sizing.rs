// SPDX-FileCopyrightText: 2024-2026 Longbridge <https://longbridge.com>
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Taken from longbridge/gpui-kit v1.0.0 (9c586e3a), crates/component/src/sizing.rs.
// Changed by saseon: kept `Size` and `Sizable` only. Removed `StyleSized` and the sizes in pixels (`table_row_height`,
// `table_cell_padding`, `input_px`, `input_py`, `list_px`, `DROPDOWN_LIST_PADDING`), which are Kit's design: a saseon
// part takes its sizes from its own tokens. Removed `Size::Size(Pixels)`, `From<Pixels>`, `as_str`, `from_str`,
// `smaller`, `larger`, `max`, `min`, the serde derives and `Sizable::prepare_for_toolbar`, which no saseon part uses
// yet. Dropped `mut` from the bodiless `with_size` and the `allow` it needed, added `#[must_use]`, and wrote the docs
// again.

/// How big a control is drawn: one of four steps, `Medium` unless told. What each step measures is the control's own.
#[derive(Clone, Default, Copy, PartialEq, Eq, Debug)]
pub enum Size {
    /// The smallest step.
    XSmall,
    /// A step under the default.
    Small,
    /// The default.
    #[default]
    Medium,
    /// A step over the default.
    Large,
}

/// A control drawn at one of the [`Size`] steps: `Medium` unless told.
pub trait Sizable: Sized {
    /// Draws the control at `size`.
    #[must_use]
    fn with_size(self, size: impl Into<Size>) -> Self;

    /// Draws the control at [`Size::XSmall`].
    #[must_use]
    #[inline(always)]
    fn xsmall(self) -> Self {
        self.with_size(Size::XSmall)
    }

    /// Draws the control at [`Size::Small`].
    #[must_use]
    #[inline(always)]
    fn small(self) -> Self {
        self.with_size(Size::Small)
    }

    /// Draws the control at [`Size::Large`].
    #[must_use]
    #[inline(always)]
    fn large(self) -> Self {
        self.with_size(Size::Large)
    }
}
