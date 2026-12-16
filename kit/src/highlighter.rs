// SPDX-FileCopyrightText: 2024-2026 Longbridge <https://longbridge.com>
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Taken from longbridge/gpui-kit v1.0.0 (9c586e3a), crates/component/src/highlighter/{mod,language_name,wasm_stub}.rs.
// Changed by saseon: only the build without tree-sitter or syntect, which is saseon's; the stub's highlight theme
// (Kit's colours, which saseon's theme replaces), its diagnostic colours and the tree-sitter types are left out, and
// `capture_names`, which Kit's diff calls but Kit's stub lacks, names nothing.

//! Syntax highlighting, as GPUI Kit has it without a parser: languages are named and registered, and nothing is
//! highlighted. An app that wants colour gives the diff its own highlighter
//! ([`DiffState::with_syntax_highlighter`](crate::diff::DiffState::with_syntax_highlighter)).

use std::{
    collections::HashMap,
    ops::Range,
    sync::{LazyLock, Mutex},
    time::Duration,
};

use gpui::{HighlightStyle, SharedString};
use gpui_base::input::{InputEdit, Rope};

pub use gpui_base::input::{
    Diagnostic, DiagnosticEntry, DiagnosticRelatedInformation, DiagnosticSet, DiagnosticSeverity,
    DiagnosticSummary, DiagnosticTag, RelatedInformation,
};

/// A highlighter for one language. With no parser it finds nothing.
pub struct SyntaxHighlighter {
    language: SharedString,
}

impl SyntaxHighlighter {
    /// A highlighter for `language`.
    pub fn new(language: impl AsRef<str>) -> Self {
        Self {
            language: language.as_ref().to_owned().into(),
        }
    }

    /// The styled ranges of `text`: none.
    pub fn highlight(&self, _text: &Rope) -> Vec<(Range<usize>, HighlightStyle)> {
        Vec::new()
    }

    /// Takes an edit; with no parser there is nothing to update, and it is done at once.
    pub fn update(
        &mut self,
        _edit: Option<InputEdit>,
        _text: &Rope,
        _timeout: Option<Duration>,
    ) -> bool {
        true
    }

    /// The highlight names of `text`'s ranges: none.
    pub(crate) fn capture_names(&mut self, _text: &Rope) -> Vec<(Range<usize>, SharedString)> {
        Vec::new()
    }

    /// Takes an edit to the tree; with no parser there is none.
    pub fn edit_tree(&mut self, _edit: Option<InputEdit>, _text: &Rope) {}

    /// The language it was made for.
    pub fn language(&self) -> &SharedString {
        &self.language
    }

    /// The text it last read: none.
    pub fn text(&self) -> &Rope {
        static EMPTY_ROPE: LazyLock<Rope> = LazyLock::new(Rope::new);
        &EMPTY_ROPE
    }
}

/// A language with a grammar: none, without a parser.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
    /// Any language.
    Unknown,
}

impl Language {
    /// The language named `name`.
    #[expect(
        clippy::should_implement_trait,
        reason = "Kit's name, and it cannot fail"
    )]
    pub fn from_str(_name: &str) -> Self {
        Language::Unknown
    }

    /// Its name.
    pub fn name(&self) -> &'static str {
        "unknown"
    }

    /// Its grammar.
    pub fn config(&self) -> GrammarConfig {
        GrammarConfig {
            name: "unknown".into(),
        }
    }

    /// Every language.
    pub fn all() -> impl Iterator<Item = Self> {
        std::iter::once(Language::Unknown)
    }
}

/// A language's grammar, by name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageConfig {
    /// The grammar's name.
    pub name: SharedString,
}

/// Explicit name for grammar resources.
pub type GrammarConfig = LanguageConfig;

impl LanguageConfig {
    /// Whether a parser stands behind it: never, here.
    pub fn has_grammar(&self) -> bool {
        false
    }
}

/// The languages an app registered.
pub struct LanguageRegistry {
    languages: Mutex<HashMap<SharedString, GrammarConfig>>,
}

impl LanguageRegistry {
    /// The one registry.
    pub fn singleton() -> &'static LazyLock<LanguageRegistry> {
        static INSTANCE: LazyLock<LanguageRegistry> = LazyLock::new(|| LanguageRegistry {
            languages: Mutex::new(HashMap::new()),
        });
        &INSTANCE
    }

    fn languages_map(&self) -> std::sync::MutexGuard<'_, HashMap<SharedString, GrammarConfig>> {
        // A panic while the lock was held left the map whole: each change is one insert.
        self.languages
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Registers `config` under the name `lang`.
    pub fn register(&self, lang: &str, config: &GrammarConfig) {
        self.languages_map()
            .insert(lang.to_string().into(), config.clone());
    }

    /// The names registered.
    pub fn languages(&self) -> Vec<SharedString> {
        self.languages_map().keys().cloned().collect()
    }

    /// The grammar registered under `name`, exactly.
    pub fn language(&self, name: &str) -> Option<GrammarConfig> {
        self.languages_map().get(name).cloned()
    }
}

/// Built-in aliases for editing defaults when no exact grammar name is registered.
/// Availability of a parser does not change what a language name means.
pub(crate) fn language_name(name: &str) -> SharedString {
    let name = name.to_lowercase();
    match name.as_str() {
        "plain" => "text".into(),
        "plaintext" => "text".into(),
        "jsonc" => "json".into(),
        "sh" => "bash".into(),
        "c++" => "cpp".into(),
        "cs" => "csharp".into(),
        "scss" => "css".into(),
        "ex" => "elixir".into(),
        "js" => "javascript".into(),
        "kt" => "kotlin".into(),
        "kts" => "kotlin".into(),
        "ktm" => "kotlin".into(),
        "makefile" => "make".into(),
        "md" => "markdown".into(),
        "mdx" => "markdown".into(),
        "markdown-inline" => "markdown_inline".into(),
        "php3" => "php".into(),
        "php4" => "php".into(),
        "php5" => "php".into(),
        "phtml" => "php".into(),
        "protobuf" => "proto".into(),
        "py" => "python".into(),
        "rb" => "ruby".into(),
        "rs" => "rust".into(),
        "ts" => "typescript".into(),
        "yml" => "yaml".into(),
        "pyi" => "python".into(),
        _ => name.into(),
    }
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "Kit's tests, kept as Kit wrote them")]
mod registry_compat_tests {
    use super::*;

    #[test]
    fn registrations_preserve_exact_names_without_alias_fallback() {
        let registry = LanguageRegistry {
            languages: Mutex::new(HashMap::new()),
        };
        registry.register(
            "json",
            &LanguageConfig {
                name: "canonical".into(),
            },
        );
        assert!(registry.language("jsonc").is_none());
        registry.register(
            "jsonc",
            &LanguageConfig {
                name: "custom alias".into(),
            },
        );
        registry.register(
            "JSON",
            &LanguageConfig {
                name: "custom uppercase".into(),
            },
        );
        assert_eq!(registry.language("json").unwrap().name, "canonical");
        assert_eq!(registry.language("jsonc").unwrap().name, "custom alias");
        assert_eq!(registry.language("JSON").unwrap().name, "custom uppercase");
        assert!(registry.language("Json").is_none());
        let mut names = registry.languages();
        names.sort();
        assert_eq!(names, vec!["JSON", "json", "jsonc"]);
        assert_eq!(language_name("pyi"), "python");
    }
}
