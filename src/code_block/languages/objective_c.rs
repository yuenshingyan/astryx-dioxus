use super::super::grammar::{CodeLanguage, ImportedSyntax};

/// Opt-in `objective-c` syntax highlighting.
pub const OBJECTIVE_C: CodeLanguage = CodeLanguage::imported(
    &["objective-c", "objc", "m", "mm"],
    ImportedSyntax::ObjectiveC,
    "id self super nil Nil YES NO SEL BOOL instancetype",
);
