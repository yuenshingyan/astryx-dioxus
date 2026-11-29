use dioxus::prelude::Callback;

use super::tokenizer::CodeToken;

/// Synchronous tokenization of `(source, language)` into UTF-8 byte ranges.
pub type CodeTokenizer = Callback<(String, String), Vec<CodeToken>>;

/// An opted-in language value, independent of the built-in identifiers.
#[derive(Clone, PartialEq)]
pub struct CodeLanguage(LanguageDefinition);

#[derive(Clone, PartialEq)]
enum LanguageDefinition {
    Custom {
        name: String,
        identifiers: Vec<String>,
        tokenize: CodeTokenizer,
    },
    Imported {
        identifiers: &'static [&'static str],
        grammar: ImportedGrammar,
    },
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct ImportedGrammar {
    pub syntax: ImportedSyntax,
    pub keywords: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ImportedSyntax {
    Dockerfile,
    Graphql,
    Java,
    Lua,
    ObjectiveC,
    Powershell,
    Ruby,
    Thrift,
    Toml,
}

/// Create a language value from a name, its aliases, and a tokenizer.
/// The tokenizer changes syntax paint only; displayed and copied source stay unchanged.
pub fn create_code_language(
    name: String,
    identifiers: Vec<String>,
    tokenize: CodeTokenizer,
) -> CodeLanguage {
    CodeLanguage(LanguageDefinition::Custom {
        name,
        identifiers,
        tokenize,
    })
}

impl CodeLanguage {
    pub(super) const fn imported(
        identifiers: &'static [&'static str],
        syntax: ImportedSyntax,
        keywords: &'static str,
    ) -> Self {
        Self(LanguageDefinition::Imported {
            identifiers,
            grammar: ImportedGrammar { syntax, keywords },
        })
    }

    /// Visible language name.
    pub fn name(&self) -> &str {
        match &self.0 {
            LanguageDefinition::Custom { name, .. } => name,
            LanguageDefinition::Imported { identifiers, .. } => identifiers[0],
        }
    }

    /// Fence aliases. The first is the identifier reflected on Code Block.
    pub fn identifiers(&self) -> impl Iterator<Item = &str> {
        let (custom, imported) = match &self.0 {
            LanguageDefinition::Custom { identifiers, .. } => (identifiers.as_slice(), &[][..]),
            LanguageDefinition::Imported { identifiers, .. } => (&[][..], *identifiers),
        };
        custom
            .iter()
            .map(String::as_str)
            .chain(imported.iter().copied())
    }

    pub(super) fn identifier(&self) -> &str {
        self.identifiers()
            .next()
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| self.name())
    }

    pub(super) fn tokenizer(&self) -> Option<CodeTokenizer> {
        match &self.0 {
            LanguageDefinition::Custom { tokenize, .. } => Some(*tokenize),
            LanguageDefinition::Imported { .. } => None,
        }
    }

    pub(super) fn grammar(&self) -> Option<Grammar> {
        match &self.0 {
            LanguageDefinition::Imported { grammar, .. } => Some(Grammar::Imported(*grammar)),
            LanguageDefinition::Custom { .. } => None,
        }
    }
}

// Language families and keywords adapted from the pinned Astryx tokenizer and grammar.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Grammar {
    JavaScript,
    Json,
    Markup,
    Css,
    Python,
    Shell,
    Php,
    Hack,
    Yaml,
    Markdown,
    C,
    Cpp,
    Sql,
    Rust,
    Kotlin,
    Swift,
    Go,
    Imported(ImportedGrammar),
}

impl Grammar {
    pub(super) fn for_identifier(identifier: &str) -> Option<Self> {
        Some(match identifier {
            "typescript" | "javascript" | "ts" | "js" | "tsx" | "jsx" => Self::JavaScript,
            "json" => Self::Json,
            "html" | "xml" | "svg" => Self::Markup,
            "css" | "scss" | "less" => Self::Css,
            "python" | "py" => Self::Python,
            "bash" | "sh" | "zsh" | "shell" => Self::Shell,
            "php" => Self::Php,
            "hack" => Self::Hack,
            "yaml" | "yml" => Self::Yaml,
            "markdown" | "md" => Self::Markdown,
            "c" | "h" => Self::C,
            "cpp" | "c++" | "cc" | "cxx" | "hpp" | "hh" => Self::Cpp,
            "sql" => Self::Sql,
            "rust" | "rs" => Self::Rust,
            "kotlin" | "kt" | "kts" => Self::Kotlin,
            "swift" => Self::Swift,
            "go" | "golang" => Self::Go,
            _ => return None,
        })
    }

    pub(super) fn base(self) -> &'static str {
        if self == Self::Json {
            "punctuation"
        } else {
            "variable"
        }
    }

    pub(super) fn is_keyword(self, word: &str) -> bool {
        const C: &str = "auto break case char const continue default do double else enum extern float for goto if inline int long register restrict return short signed sizeof static struct switch typedef union unsigned void volatile while bool true false NULL nullptr";
        let words = match self {
            Self::Imported(grammar) if grammar.syntax == ImportedSyntax::ObjectiveC
                && Self::Cpp.is_keyword(word) => return true,
            Self::Imported(grammar) => grammar.keywords,
            Self::C | Self::Cpp if C.split_ascii_whitespace().any(|keyword| keyword == word) => return true,
            Self::Cpp => "alignas alignof catch class concept constexpr consteval co_await co_return co_yield decltype delete explicit export friend mutable namespace new noexcept operator override private protected public requires static_assert template this throw try typename using virtual final",
            Self::JavaScript => "const let var function class if else for while return import export from default async await try catch throw new typeof instanceof interface type enum extends implements switch case break continue do in of void null undefined true false this super yield delete static public private protected readonly abstract as is keyof declare module namespace require",
            Self::Python => "def class if elif else for while return import from as with try except raise True False None and or not in is lambda yield async await pass break continue del global nonlocal assert finally print self cls",
            Self::Shell => "if then else elif fi for do done while until case esac function in select return exit local export source alias unalias readonly shift eval exec set unset trap wait read echo printf test true false",
            Self::Css => "important inherit initial unset revert auto none",
            Self::Php => "function class if else elseif for foreach while return echo public private protected static new try catch throw namespace use require require_once include include_once extends implements interface abstract final const var true false null array isset unset empty list match enum switch case break continue do yield fn",
            Self::Hack => "function class if else for foreach while return echo public private protected static new try catch throw namespace use require include extends implements interface abstract final const shape vec dict keyset async await concurrent enum type newtype tuple inout",
            Self::Sql => return "select from where and or not in is null as join inner left right full outer cross on group by order having limit offset union all distinct insert into values update set delete create table view index drop alter add primary key foreign references with case when then else end exists between like asc desc true false default returning interval"
                .split_ascii_whitespace().any(|keyword| keyword.eq_ignore_ascii_case(word)),
            Self::Rust => "as async await break const continue crate dyn else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait true type unsafe use where while",
            Self::Kotlin => "as break class continue do else false for fun if in interface is null object package return super this throw true try typealias val var when while by constructor init companion data sealed enum open override private protected public internal suspend inline lateinit import",
            Self::Swift => "associatedtype class deinit enum extension func import init inout internal let open operator private protocol public static struct subscript typealias var break case continue default defer do else fallthrough for guard if in repeat return switch where while as catch false is nil rethrows super self Self throw throws true try async await actor some any",
            Self::Go => "break case chan const continue default defer else fallthrough for func go goto if import interface map package range return select struct switch type var true false nil iota",
            _ => return false,
        };
        words
            .split_ascii_whitespace()
            .any(|keyword| keyword == word)
    }

    pub(super) fn has_c_comments(self) -> bool {
        if let Self::Imported(grammar) = self {
            return matches!(
                grammar.syntax,
                ImportedSyntax::Java | ImportedSyntax::ObjectiveC | ImportedSyntax::Thrift
            );
        }
        matches!(
            self,
            Self::JavaScript
                | Self::Css
                | Self::Php
                | Self::Hack
                | Self::C
                | Self::Cpp
                | Self::Rust
                | Self::Kotlin
                | Self::Swift
                | Self::Go
        )
    }

    pub(super) fn is_c_like(self) -> bool {
        if let Self::Imported(grammar) = self {
            return !matches!(
                grammar.syntax,
                ImportedSyntax::Toml | ImportedSyntax::Dockerfile
            );
        }
        matches!(
            self,
            Self::C | Self::Cpp | Self::Rust | Self::Kotlin | Self::Swift | Self::Go
        )
    }
}
