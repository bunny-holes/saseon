// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0

//! Implementations matched to the pinned standalone GPUI release.

use syn::{DeriveInput, Ident};

pub(super) mod bench;
pub(super) mod derive_action;
pub(super) mod derive_app_context;
pub(super) mod derive_inspector_reflection;
pub(super) mod derive_into_element;
pub(super) mod derive_render;
pub(super) mod derive_visual_context;
pub(super) mod property_test;
pub(super) mod register_action;
pub(super) mod styles;
pub(super) mod test;

fn get_simple_attribute_field(ast: &DeriveInput, name: &str) -> Option<Ident> {
    let syn::Data::Struct(data) = &ast.data else {
        return None;
    };
    data.fields
        .iter()
        .find(|field| field.attrs.iter().any(|attr| attr.path().is_ident(name)))?
        .ident
        .clone()
}
