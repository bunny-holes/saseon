// SPDX-FileCopyrightText: 2024-2026 Longbridge <https://longbridge.com>
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Taken from longbridge/gpui-kit v1.0.0 (9c586e3a), crates/macros/src/derive_into_plot.rs and crate_path.rs.
// Changed by saseon: the derive names saseon's paths, found under the name the app gives saseon, in place of Kit's or
// GPUI's; Kit's `icon_named!` is left out, as saseon draws its own icons; documented for `missing_docs`.

//! The derive macros saseon takes from GPUI Kit. An app reaches them through saseon: `saseon::plot::IntoPlot`.

#![forbid(unsafe_code)]

use proc_macro::TokenStream;
use proc_macro_crate::{FoundCrate, crate_name};
use proc_macro2::{Ident, Span};
use quote::quote;
use syn::{DeriveInput, parse_macro_input};

/// Makes a type that implements saseon's `plot::Plot` an element, as GPUI Kit's `#[derive(IntoPlot)]`: it is drawn
/// in a `plot::PlotElement`.
///
/// The app depends on `saseon`, under that name or another; the derive finds it in the app's manifest.
#[proc_macro_derive(IntoPlot)]
pub fn derive_into_plot(input: TokenStream) -> TokenStream {
    let ast = parse_macro_input!(input as DeriveInput);
    let type_name = &ast.ident;
    let (impl_generics, type_generics, where_clause) = ast.generics.split_for_impl();
    let saseon = match crate_name("saseon") {
        Ok(FoundCrate::Itself) => quote!(crate),
        Ok(FoundCrate::Name(name)) => {
            let name = Ident::new(&name, Span::call_site());
            quote!(::#name)
        }
        Err(error) => {
            return syn::Error::new(
                Span::call_site(),
                format!("IntoPlot needs a dependency on saseon: {error}"),
            )
            .into_compile_error()
            .into();
        }
    };
    quote! {
        impl #impl_generics #saseon::IntoElement for #type_name #type_generics #where_clause {
            type Element = #saseon::plot::PlotElement<Self>;

            fn into_element(self) -> Self::Element {
                #saseon::plot::PlotElement::new(self)
            }
        }
    }
    .into()
}
