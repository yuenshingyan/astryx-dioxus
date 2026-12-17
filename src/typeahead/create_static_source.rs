use std::fmt::{Display, Formatter};
use std::rc::Rc;

use dioxus::prelude::dioxus_core::Runtime;
use dioxus::prelude::*;

use super::{
    TypeaheadOption, TypeaheadSearchContext, TypeaheadSearchResult, TypeaheadSearchSource,
};

/// Extracts additional substring search terms without changing an entry.
pub type StaticSourceKeywords = Rc<dyn Fn(&TypeaheadOption) -> Vec<String>>;

/// Optional search terms for [`create_static_source_with_options`].
#[derive(Clone, Default)]
pub struct CreateStaticSourceOptions {
    /// Checked only when the label does not match a nonblank query.
    pub keywords: Option<StaticSourceKeywords>,
}

/// A synchronous, caller-owned source with source-order bootstrap and search.
///
/// Construction and lookup need no Dioxus runtime. Clones share the original
/// entries and keyword extractor. Returned entries retain all option metadata.
#[derive(Clone)]
pub struct StaticTypeaheadSource {
    items: Rc<Vec<TypeaheadOption>>,
    keywords: Option<StaticSourceKeywords>,
}

/// Creates a case-insensitive, trimmed substring search over entry labels.
///
/// Use [`create_static_source_with_options`] to include additional search terms.
pub fn create_static_source(items: Vec<TypeaheadOption>) -> StaticTypeaheadSource {
    create_static_source_with_options(items, CreateStaticSourceOptions::default())
}

/// Creates a static source with optional additional search terms.
///
/// Blank queries and bootstrap return every entry in its original order.
/// Neither operation invokes the keyword extractor. This utility does not sort,
/// deduplicate, validate IDs, or remove disabled entries; consumers own those rules.
pub fn create_static_source_with_options(
    items: Vec<TypeaheadOption>,
    options: CreateStaticSourceOptions,
) -> StaticTypeaheadSource {
    StaticTypeaheadSource {
        items: Rc::new(items),
        keywords: options.keywords,
    }
}

impl StaticTypeaheadSource {
    /// Returns the original entries in source order, including disabled entries.
    pub fn bootstrap(&self) -> Vec<TypeaheadOption> {
        self.items.as_ref().clone()
    }

    /// Searches labels, then optional keywords, using a trimmed lowercase query.
    pub fn search(&self, query: &str) -> Vec<TypeaheadOption> {
        let needle = query.to_lowercase();
        // Match JavaScript String.trim: FEFF is whitespace, but NEL is not.
        let needle = needle.trim_matches(is_ecmascript_whitespace);
        if needle.is_empty() {
            return self.bootstrap();
        }
        self.items
            .iter()
            .filter(|item| {
                item.label.to_lowercase().contains(needle)
                    || self.keywords.as_ref().is_some_and(|keywords| {
                        keywords(item)
                            .iter()
                            .any(|keyword| keyword.to_lowercase().contains(needle))
                    })
            })
            .cloned()
            .collect()
    }

    /// Adapts this source to the existing callback-based Typeahead API.
    ///
    /// Call inside a Dioxus component scope and retain the result across renders.
    /// The callbacks belong to that scope. Outside a runtime or component scope,
    /// this returns an error instead of allocating callbacks or panicking.
    pub fn try_into_search_source(self) -> Result<TypeaheadSearchSource, StaticSourceScopeError> {
        let has_scope = Runtime::try_current()
            .and_then(|runtime| runtime.try_current_scope_id())
            .is_some();
        if !has_scope {
            return Err(StaticSourceScopeError);
        }
        let bootstrap_source = self.clone();
        Ok(TypeaheadSearchSource::Custom {
            search: Callback::new(move |(query, _): (String, TypeaheadSearchContext)| {
                TypeaheadSearchResult::Ready(self.search(&query))
            }),
            bootstrap: Some(Callback::new(move |()| {
                TypeaheadSearchResult::Ready(bootstrap_source.bootstrap())
            })),
        })
    }
}

pub(crate) fn is_ecmascript_whitespace(character: char) -> bool {
    matches!(
        character,
        '\u{0009}'..='\u{000d}'
            | '\u{0020}'
            | '\u{00a0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200a}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202f}'
            | '\u{205f}'
            | '\u{3000}'
            | '\u{feff}'
    )
}

/// Callback adaptation requires a current Dioxus component scope.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StaticSourceScopeError;

impl Display for StaticSourceScopeError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(
            "Cannot create Typeahead source callbacks without a current Dioxus component scope",
        )
    }
}

impl std::error::Error for StaticSourceScopeError {}
