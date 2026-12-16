//! Syntax highlighting, as GPUI Kit has it without a parser (its build without `tree-sitter` or `syntect`): languages
//! are named and registered in the [`LanguageRegistry`], and a [`SyntaxHighlighter`] finds nothing. Kit's
//! `HighlightTheme`, the colours of its syntax, is Kit's theme, which saseon's [`crate::Theme`] replaces.

pub use saseon_kit::highlighter::*;
