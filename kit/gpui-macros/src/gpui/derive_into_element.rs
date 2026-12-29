// SPDX-FileCopyrightText: 2022-2025 Zed Industries, Inc.
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// From zed-industries/gpui v0.3.0 (531fd5df), crates/gpui_macros/src/derive_into_element.rs.
// Changed by saseon: generate paths through the application’s saseon dependency.

use proc_macro::TokenStream;
use quote::quote;
use syn::{DeriveInput, parse_macro_input};

pub(crate) fn derive_into_element(input: TokenStream) -> TokenStream {
    let gpui = crate::saseon_path();
    let ast = parse_macro_input!(input as DeriveInput);
    let type_name = &ast.ident;
    let (impl_generics, type_generics, where_clause) = ast.generics.split_for_impl();

    let r#gen = quote! {
        impl #impl_generics #gpui::IntoElement for #type_name #type_generics
        #where_clause
        {
            type Element = #gpui::ViewElement<Self>;

            #[track_caller]
            fn into_element(self) -> Self::Element {
                #gpui::ViewElement::new(self)
            }

            #[track_caller]
            #[inline(never)]
            fn into_any_element(self) -> #gpui::AnyElement {
                #gpui::Element::into_any(self.into_element())
            }
        }
    };

    r#gen.into()
}
