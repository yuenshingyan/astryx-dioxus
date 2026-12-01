use super::super::grammar::{CodeLanguage, ImportedSyntax};

/// Opt-in `java` syntax highlighting.
pub const JAVA: CodeLanguage = CodeLanguage::imported(
    &["java"],
    ImportedSyntax::Java,
    "abstract assert boolean break byte case catch char class const continue default do double else enum extends final finally float for if implements import instanceof int interface long native new package private protected public return short static super switch synchronized this throw throws transient try var void volatile while record sealed permits yield true false null",
);
