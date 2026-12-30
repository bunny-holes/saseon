// SPDX-FileCopyrightText: 2022-2025 Zed Industries, Inc.
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// From zed-industries/gpui v0.3.0 (531fd5df), crates/gpui_macros/src/derive_render.rs.
// Changed by saseon: generate paths through the application’s saseon dependency and match the Render return type.

use proc_macro::TokenStream;
use quote::quote;
use syn::{DeriveInput, parse_macro_input};

pub(crate) fn derive_render(input: TokenStream) -> TokenStream {
    let gpui = crate::saseon_path();
    let ast = parse_macro_input!(input as DeriveInput);
    let type_name = &ast.ident;
    let (impl_generics, type_generics, where_clause) = ast.generics.split_for_impl();

    let r#gen = quote! {
        impl #impl_generics #gpui::Render for #type_name #type_generics
        #where_clause
        {
            fn render(&mut self, _window: &mut #gpui::Window, _cx: &mut #gpui::Context<Self>) -> impl #gpui::IntoElement {
                #gpui::Empty
            }
        }
    };

    r#gen.into()
}
