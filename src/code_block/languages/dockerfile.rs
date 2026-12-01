use super::super::grammar::{CodeLanguage, ImportedSyntax};

/// Opt-in `dockerfile` syntax highlighting.
pub const DOCKERFILE: CodeLanguage = CodeLanguage::imported(
    &["dockerfile", "docker"],
    ImportedSyntax::Dockerfile,
    "FROM RUN CMD LABEL EXPOSE ENV ADD COPY ENTRYPOINT VOLUME USER WORKDIR ARG ONBUILD STOPSIGNAL HEALTHCHECK SHELL",
);
