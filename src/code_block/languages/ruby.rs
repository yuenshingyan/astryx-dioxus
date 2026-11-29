use super::super::grammar::{CodeLanguage, ImportedSyntax};

/// Opt-in `ruby` syntax highlighting.
pub const RUBY: CodeLanguage = CodeLanguage::imported(
    &["ruby", "rb"],
    ImportedSyntax::Ruby,
    "alias and begin break case class def defined do else elsif end ensure false for if in module next nil not or redo rescue retry return self super then true undef unless until when while yield require attr_accessor",
);
