use super::super::grammar::{CodeLanguage, ImportedSyntax};

/// Opt-in `lua` syntax highlighting.
pub const LUA: CodeLanguage = CodeLanguage::imported(
    &["lua"],
    ImportedSyntax::Lua,
    "and break do else elseif end false for function goto if in local nil not or repeat return then true until while",
);
