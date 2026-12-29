// SPDX-FileCopyrightText: 2024-2026 Longbridge <https://longbridge.com>
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Taken from longbridge/gpui-kit v1.0.0 (9c586e3a), crates/macros/src/derive_into_plot.rs and crate_path.rs.
// Changed by saseon: the derive names saseon's paths, found under the name the app gives saseon, in place of Kit's or
// GPUI's; Kit's `icon_named!` is left out, as saseon draws its own icons; documented for `missing_docs`.

//! GPUI macros and GPUI Kit's `IntoPlot`, exported by saseon.
//!
//! GPUI 0.3 emits absolute paths to `::gpui`. Kit 1.2 uses gpui-pre-macros, which looks up the
//! package named `gpui-kit`. Resolve the actual Cargo dependency here, including renamed dependencies.
//! Only the generated references use that path. The caller’s code and string literals stay intact.

#![forbid(unsafe_code)]

use proc_macro::TokenStream;
use proc_macro_crate::{FoundCrate, crate_name};
use proc_macro2::{Ident, Span};
use quote::quote;
use syn::{DeriveInput, parse_macro_input};

mod gpui;

/// The same path for the element, action, style, test and plot macros.
fn saseon_path() -> proc_macro2::TokenStream {
    match crate_name("saseon") {
        // Rustdoc builds examples as separate crates with the library's manifest.
        // The absolute path works there and inside the library itself.
        Ok(FoundCrate::Itself) => quote!(::saseon),
        Ok(FoundCrate::Name(name)) => {
            let name = Ident::new(&name, Span::call_site());
            quote!(::#name)
        }
        Err(error) => syn::Error::new(Span::call_site(), error).into_compile_error(),
    }
}

/// Makes a type that implements saseon's `plot::Plot` an element, as GPUI Kit's `#[derive(IntoPlot)]`: it is drawn
/// in a `plot::PlotElement`.
///
/// The app depends on `saseon`, under that name or another; the derive finds it in the app's manifest.
#[proc_macro_derive(IntoPlot)]
pub fn derive_into_plot(input: TokenStream) -> TokenStream {
    let ast = parse_macro_input!(input as DeriveInput);
    let type_name = &ast.ident;
    let (impl_generics, type_generics, where_clause) = ast.generics.split_for_impl();
    let saseon = saseon_path();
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

/// Implements and registers a GPUI action. Use `#[action(no_register)]` for manual registration.
#[proc_macro_derive(Action, attributes(action))]
pub fn derive_action(input: TokenStream) -> TokenStream {
    gpui::derive_action::derive_action(input)
}

/// Registers a type with a manual implementation of the action trait.
#[proc_macro]
pub fn register_action(input: TokenStream) -> TokenStream {
    gpui::register_action::register_action(input)
}

/// Makes a `RenderOnce` value usable as a child element.
#[proc_macro_derive(IntoElement)]
pub fn derive_into_element(input: TokenStream) -> TokenStream {
    gpui::derive_into_element::derive_into_element(input)
}

/// Implements `Render` with an empty element.
#[proc_macro_derive(Render)]
pub fn derive_render(input: TokenStream) -> TokenStream {
    gpui::derive_render::derive_render(input)
}

/// Delegates application context operations to the field marked `#[app]`.
#[proc_macro_derive(AppContext, attributes(app))]
pub fn derive_app_context(input: TokenStream) -> TokenStream {
    gpui::derive_app_context::derive_app_context(input)
}

/// Delegates visual context operations to the fields marked `#[app]` and `#[window]`.
#[proc_macro_derive(VisualContext, attributes(window, app))]
pub fn derive_visual_context(input: TokenStream) -> TokenStream {
    gpui::derive_visual_context::derive_visual_context(input)
}

/// Runs a synchronous or asynchronous test with the GPUI scheduler and its requested app contexts.
#[proc_macro_attribute]
pub fn test(args: TokenStream, function: TokenStream) -> TokenStream {
    gpui::test::test(args, function)
}

/// Runs a property test with the GPUI scheduler.
#[proc_macro_attribute]
pub fn property_test(args: TokenStream, function: TokenStream) -> TokenStream {
    gpui::property_test::test(args.into(), function.into()).into()
}

/// Runs a benchmark with the GPUI scheduler and platform.
#[proc_macro_attribute]
pub fn bench(args: TokenStream, function: TokenStream) -> TokenStream {
    gpui::bench::bench(args, function)
}

/// Exposes a trait's builder methods for inspection.
#[proc_macro_attribute]
pub fn derive_inspector_reflection(args: TokenStream, input: TokenStream) -> TokenStream {
    gpui::derive_inspector_reflection::derive_inspector_reflection(args, input)
}

macro_rules! style_macros {
    ($($name:ident),* $(,)?) => {
        $(
            #[doc = concat!("Generates GPUI’s `", stringify!($name), "` methods using the saseon dependency.")]
            #[proc_macro]
            pub fn $name(input: TokenStream) -> TokenStream {
                gpui::styles::$name(input)
            }
        )*
    };
}

style_macros!(
    style_helpers,
    visibility_style_methods,
    margin_style_methods,
    padding_style_methods,
    position_style_methods,
    overflow_style_methods,
    cursor_style_methods,
    border_style_methods,
    box_shadow_style_methods,
);
