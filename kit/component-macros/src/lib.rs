// SPDX-FileCopyrightText: 2024-2026 Longbridge <https://longbridge.com>
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Adapted from longbridge/gpui-kit v1.2.0 (418ca938), crates/component-macros/src/
// lib.rs, derive_into_plot.rs and crate_path.rs. Resolve both APIs through the
// consumer's Cargo name for saseon, including in generated icon declarations.

//! GPUI Kit's component macros for `saseon::component` and `saseon::plot`.

#![forbid(unsafe_code)]

use proc_macro::TokenStream;
use proc_macro_crate::{FoundCrate, crate_name};
use proc_macro2::{Ident, Span, TokenStream as Tokens};
use quote::quote;
use syn::{DeriveInput, parse_macro_input};

mod icons;

fn saseon() -> syn::Result<Tokens> {
    match crate_name("saseon") {
        // Also works in rustdoc examples built with the library's own manifest.
        Ok(FoundCrate::Itself) => Ok(quote!(::saseon)),
        Ok(FoundCrate::Name(name)) => {
            let name = Ident::new(&name, Span::call_site());
            Ok(quote!(::#name))
        }
        Err(error) => Err(syn::Error::new(Span::call_site(), error)),
    }
}

/// Turn a custom `Plot` into an element drawn by `saseon::component::plot::PlotElement`.
#[proc_macro_derive(IntoPlot)]
pub fn derive_into_plot(input: TokenStream) -> TokenStream {
    let ast = parse_macro_input!(input as DeriveInput);
    let saseon = match saseon() {
        Ok(path) => path,
        Err(error) => return error.into_compile_error().into(),
    };
    let name = &ast.ident;
    let (impl_generics, type_generics, where_clause) = ast.generics.split_for_impl();
    quote! {
        impl #impl_generics #saseon::IntoElement for #name #type_generics #where_clause {
            type Element = #saseon::component::plot::PlotElement<Self>;

            fn into_element(self) -> Self::Element {
                #saseon::component::plot::PlotElement::new(self)
            }
        }
    }
    .into()
}

/// Make an icon enum from the SVGs in a directory, as in GPUI Kit.
///
/// `icon_named!(MyIcon, "icons", [Debug, Copy])` scans the calling package's
/// `icons` directory. Use `"$MY_ICONS"` for a directory supplied at build
/// time. The derive list is optional. The enum derives `IntoElement` and
/// `Clone` and implements `IconNamed`. Implement `RenderOnce` for the enum
/// and serve the files at `icons/<filename>.svg` in the app's asset source.
#[proc_macro]
pub fn icon_named(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as icons::Input);
    icons::expand(input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
