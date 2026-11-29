use super::super::grammar::{CodeLanguage, ImportedSyntax};

/// Opt-in `thrift` syntax highlighting.
pub const THRIFT: CodeLanguage = CodeLanguage::imported(
    &["thrift"],
    ImportedSyntax::Thrift,
    "namespace include cpp_include typedef enum struct union exception service extends oneway void throws const required optional bool byte i8 i16 i32 i64 double string binary list set map true false",
);
