use super::super::grammar::{CodeLanguage, ImportedSyntax};

/// Opt-in `powershell` syntax highlighting.
pub const POWERSHELL: CodeLanguage = CodeLanguage::imported(
    &["powershell", "ps1", "pwsh"],
    ImportedSyntax::Powershell,
    "begin break catch class continue data do dynamicparam else elseif end exit filter finally for foreach function if in param process return switch throw trap try until using while",
);
