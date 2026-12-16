// SPDX-FileCopyrightText: 2024-2026 Longbridge <https://longbridge.com>
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Taken from longbridge/gpui-kit v1.0.0 (9c586e3a), crates/component/src/element_ext.rs.
// Changed by saseon: kept `ChildElement` and `AnyChildElement` without the re-export of the behaviour layer's
// `ElementExt`; `with_ix` is declared without the `mut` pattern Kit silences a lint for; `Sizable` and `Size` are this
// crate's; wrote the docs.

//! A child that its parent tells where it stands and how big to be: a table's sections, rows and cells.

use gpui::{AnyElement, IntoElement};

use crate::{Sizable, Size};

#[derive(Default)]
struct ChildElementOptions {
    ix: usize,
    size: Size,
}

/// An element its parent tells its place among its siblings ([`Self::with_ix`]) and its size ([`Sizable`]) as it lays
/// them out: a table's rows take their row number from it, and every part of a table the table's size.
pub trait ChildElement: Sizable + IntoElement {
    /// The element at place `ix` among its siblings, from 0.
    #[must_use]
    fn with_ix(self, ix: usize) -> Self;
}

/// A child of any [`ChildElement`] type, waiting for its place and size.
pub struct AnyChildElement(Box<dyn FnOnce(ChildElementOptions) -> AnyElement>);

impl AnyChildElement {
    /// Holds `element` until its parent places it.
    pub fn new(element: impl ChildElement + 'static) -> Self {
        Self(Box::new(|options| {
            element
                .with_ix(options.ix)
                .with_size(options.size)
                .into_any_element()
        }))
    }

    /// The element at place `ix`, at `size`.
    pub fn into_any(self, ix: usize, size: Size) -> AnyElement {
        (self.0)(ChildElementOptions { ix, size })
    }
}
