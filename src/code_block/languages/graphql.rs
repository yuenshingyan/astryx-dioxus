use super::super::grammar::{CodeLanguage, ImportedSyntax};

/// Opt-in `graphql` syntax highlighting.
pub const GRAPHQL: CodeLanguage = CodeLanguage::imported(
    &["graphql", "gql"],
    ImportedSyntax::Graphql,
    "query mutation subscription fragment on type input enum interface union scalar schema extend directive implements repeatable true false null",
);
