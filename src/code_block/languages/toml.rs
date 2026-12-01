use super::super::grammar::{CodeLanguage, ImportedSyntax};

/// Opt-in `toml` syntax highlighting.
pub const TOML: CodeLanguage =
    CodeLanguage::imported(&["toml"], ImportedSyntax::Toml, "true false");
