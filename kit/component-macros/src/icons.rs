// SPDX-FileCopyrightText: 2024-2026 Longbridge <https://longbridge.com>
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Adapted from longbridge/gpui-kit v1.2.0 (418ca938), crates/component-macros/src/lib.rs.
// Keep Kit's file naming and asset paths. Qualify generated types through saseon and
// report bad directories, identifiers and collisions at the macro input.

use std::collections::BTreeMap;
use std::path::PathBuf;

use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{Ident, LitStr, Path, Token};

pub(super) struct Input {
    name: Ident,
    directory: LitStr,
    derives: Punctuated<Path, Token![,]>,
}

impl Parse for Input {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let name = input.parse()?;
        input.parse::<Token![,]>()?;
        let directory = input.parse()?;
        let mut derives = Punctuated::new();
        if input.peek(Token![,]) {
            input.parse::<Token![,]>()?;
            let content;
            syn::bracketed!(content in input);
            derives = content.parse_terminated(Path::parse, Token![,])?;
        }
        Ok(Self {
            name,
            directory,
            derives,
        })
    }
}

fn pascal_case(filename: &str) -> String {
    filename
        .strip_suffix(".svg")
        .unwrap_or(filename)
        .split(['-', '_', '.'])
        .filter(|part| !part.is_empty())
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) if first.is_ascii_digit() => word.to_string(),
                Some(first) => {
                    let mut result = String::with_capacity(word.len());
                    result.extend(first.to_uppercase());
                    result.push_str(&chars.as_str().to_lowercase());
                    result
                }
            }
        })
        .collect()
}

fn directory(literal: &LitStr) -> syn::Result<PathBuf> {
    let path = literal.value();
    let (variable, suffix) = match path.strip_prefix('$') {
        Some(variable) if variable.is_empty() || variable.contains(['=', '\0']) => {
            return Err(syn::Error::new(
                literal.span(),
                "expected a build-time variable name after `$`",
            ));
        }
        Some(variable) => (variable, ""),
        None => ("CARGO_MANIFEST_DIR", path.as_str()),
    };
    let root = std::env::var_os(variable)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            syn::Error::new(
                literal.span(),
                format!("icon_named! needs `{variable}` at compile time"),
            )
        })?;
    Ok(PathBuf::from(root).join(suffix))
}

fn variants(literal: &LitStr) -> syn::Result<Vec<(Ident, String)>> {
    let folder = directory(literal)?;
    let io_error = |error: std::io::Error| {
        syn::Error::new(
            literal.span(),
            format!("cannot read icon directory {}: {error}", folder.display()),
        )
    };
    let mut names = BTreeMap::new();
    for entry in std::fs::read_dir(&folder).map_err(io_error)? {
        let entry = entry.map_err(io_error)?;
        let path = entry.path();
        if path.extension().is_none_or(|ext| ext != "svg") || !path.is_file() {
            continue;
        }
        let file = entry
            .file_name()
            .into_string()
            .map_err(|_| syn::Error::new(literal.span(), "expected a UTF-8 SVG filename"))?;
        let mut name = pascal_case(&file);
        if name.starts_with(|c: char| c.is_ascii_digit()) {
            name.insert_str(0, "Icon");
        }
        let variant = syn::parse_str::<Ident>(&name).map_err(|_| {
            syn::Error::new(
                literal.span(),
                format!("cannot use `{file}` as an icon variant"),
            )
        })?;
        if let Some((_, previous)) = names.get(&name) {
            return Err(syn::Error::new(
                literal.span(),
                format!("both `{previous}` and `{file}` name the icon `{name}`"),
            ));
        }
        names.insert(name, (variant, file));
    }
    Ok(names.into_values().collect())
}

pub(super) fn expand(input: Input) -> syn::Result<TokenStream> {
    let Input {
        name,
        directory,
        derives,
    } = input;
    let saseon = super::saseon()?;
    let entries = variants(&directory)?;
    let tags: Vec<_> = entries.iter().map(|(variant, _)| variant).collect();
    let paths: Vec<_> = entries
        .iter()
        .map(|(_, file)| format!("icons/{file}"))
        .collect();
    let derives = derives
        .iter()
        .filter(|path| !path.is_ident("Clone") && !path.is_ident("IntoElement"));
    Ok(quote! {
        #[doc = "An icon from the application's asset source."]
        #[derive(#saseon::IntoElement, ::core::clone::Clone, #(#derives),*)]
        pub enum #name {
            #(#[doc = #paths] #tags,)*
        }

        impl #saseon::component::IconNamed for #name {
            fn path(self) -> #saseon::SharedString {
                match self {
                    #(Self::#tags => #saseon::SharedString::new_static(#paths),)*
                }
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pascal_case_basic() {
        assert_eq!(pascal_case("arrow-right.svg"), "ArrowRight");
        assert_eq!(pascal_case("home.svg"), "Home");
        assert_eq!(pascal_case("x-circle.svg"), "XCircle");

        assert_eq!(pascal_case("some_icon_name.svg"), "SomeIconName");
        assert_eq!(pascal_case("arrow_up_down.svg"), "ArrowUpDown");

        assert_eq!(pascal_case("kebab-case_mixed.svg"), "KebabCaseMixed");
        assert_eq!(pascal_case("icon-with_under.svg"), "IconWithUnder");

        assert_eq!(pascal_case("icon-123.svg"), "Icon123");
        assert_eq!(pascal_case("arrow-2x.svg"), "Arrow2x");
        assert_eq!(pascal_case("24-hour.svg"), "24Hour");

        assert_eq!(pascal_case("arrow--right.svg"), "ArrowRight");
        assert_eq!(pascal_case("icon__name.svg"), "IconName");
        assert_eq!(pascal_case("multiple---dash.svg"), "MultipleDash");

        assert_eq!(pascal_case("a.svg"), "A");
        assert_eq!(pascal_case("-leading.svg"), "Leading");
        assert_eq!(pascal_case("trailing-.svg"), "Trailing");
        assert_eq!(pascal_case("-.svg"), "");

        assert_eq!(pascal_case("arrow-right"), "ArrowRight");
        assert_eq!(pascal_case("home"), "Home");

        assert_eq!(pascal_case("hello.svg"), "Hello");
        assert_eq!(pascal_case("WORLD.svg"), "World");
        assert_eq!(pascal_case("iOS-icon.svg"), "IosIcon");
        assert_eq!(pascal_case("API-key.svg"), "ApiKey");
    }
}
