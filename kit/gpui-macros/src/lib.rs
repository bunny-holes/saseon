// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0

//! GPUI's derive, action, style and test macros for the saseon application API.
//!
//! Official GPUI 0.3 hardcodes `::gpui`. Kit's `gpui-pre-macros` discovers `gpui-kit`.
//! Only the generated references use the name the calling crate gives saseon.

#![forbid(unsafe_code)]

use proc_macro::TokenStream;
use proc_macro_crate::{FoundCrate, crate_name};
use proc_macro2::{Ident, Span};
use quote::quote;

mod gpui;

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
