mod base_typeahead;
mod component;
mod create_static_source;
mod typeahead_item;
mod types;

pub(crate) use base_typeahead::search::{SearchPhase, use_search_state};
pub use base_typeahead::{BaseTypeahead, BaseTypeaheadOption, BaseTypeaheadProps};

pub use component::{Typeahead, TypeaheadProps, TypeaheadWithOptions, TypeaheadWithOptionsProps};
pub(crate) use create_static_source::is_ecmascript_whitespace;
pub use create_static_source::{
    CreateStaticSourceOptions, StaticSourceKeywords, StaticSourceScopeError, StaticTypeaheadSource,
    create_static_source, create_static_source_with_options,
};
pub use typeahead_item::{TypeaheadItem, TypeaheadItemContent, TypeaheadItemProps};
pub use types::{
    TypeaheadDialogRenderProps, TypeaheadHandle, TypeaheadListboxRenderProps, TypeaheadMenu,
    TypeaheadOption, TypeaheadSearchContext, TypeaheadSearchResult, TypeaheadSearchSource,
    TypeaheadStatusPlacement,
};
