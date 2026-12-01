use std::collections::HashSet;
use std::future::Future;
use std::pin::Pin;

use dioxus::core::Task;
use dioxus::prelude::*;

use crate::BaseTypeaheadOption;

/// A source request. An empty query denotes a bootstrap request.
#[derive(Clone)]
pub struct TokenizerSearchRequest {
    /// Text typed into the field.
    pub query: String,
    /// Publish provisional matches. Later updates and the final return append unseen IDs.
    pub update: EventHandler<Vec<BaseTypeaheadOption>>,
}

/// Final result of a caller-owned asynchronous search.
pub type TokenizerSearchFuture = Pin<Box<dyn Future<Output = Vec<BaseTypeaheadOption>>>>;

/// Supplies search and bootstrap results to a configurable Tokenizer.
#[derive(Clone, PartialEq)]
pub enum TokenizerSearchSource {
    /// Immediate results, with no debounce.
    Local(Callback<TokenizerSearchRequest, Vec<BaseTypeaheadOption>>),
    /// Bootstrap is immediate; typed queries observe the configured debounce.
    Async(Callback<TokenizerSearchRequest, TokenizerSearchFuture>),
}

pub(super) fn unique(
    items: impl IntoIterator<Item = BaseTypeaheadOption>,
) -> Vec<BaseTypeaheadOption> {
    let mut ids = HashSet::new();
    items
        .into_iter()
        .filter(|item| !item.id.is_empty() && ids.insert(item.id.clone()))
        .collect()
}

pub(super) fn local_matches(
    options: &[BaseTypeaheadOption],
    query: &str,
) -> Vec<BaseTypeaheadOption> {
    let needle = query.trim().to_lowercase();
    unique(
        options
            .iter()
            .filter(|item| item.label.to_lowercase().contains(&needle))
            .cloned(),
    )
}

pub(super) fn create_candidate<'a>(
    text: &str,
    existing: impl IntoIterator<Item = &'a BaseTypeaheadOption>,
) -> Option<BaseTypeaheadOption> {
    let text = text.trim();
    let normalized = text.to_lowercase();
    if text.is_empty()
        || existing
            .into_iter()
            .any(|item| item.id == text || item.label.to_lowercase() == normalized)
    {
        return None;
    }
    Some(BaseTypeaheadOption {
        id: text.to_owned(),
        label: text.to_owned(),
        description: None,
    })
}

fn append_matches(rows: &mut Vec<BaseTypeaheadOption>, matches: Vec<BaseTypeaheadOption>) {
    *rows = unique(std::mem::take(rows).into_iter().chain(matches));
}

#[derive(Clone, Default, PartialEq)]
struct SearchResults {
    query: Option<String>,
    rows: Vec<BaseTypeaheadOption>,
    is_busy: bool,
}

#[derive(Clone, Copy, Default)]
struct PendingSearch {
    task: Option<Task>,
    timer: Option<document::Eval>,
}

impl PendingSearch {
    fn cancel(self) {
        if let Some(timer) = self.timer {
            let _ = timer.send(0);
        }
        if let Some(task) = self.task {
            task.cancel();
        }
    }
}

pub(super) fn use_tokenizer_search(
    source: Option<TokenizerSearchSource>,
    query: Option<String>,
    debounce_ms: u32,
) -> (Vec<BaseTypeaheadOption>, bool) {
    let mut pending = use_hook(|| CopyValue::new(PendingSearch::default()));
    let mut results = use_signal(SearchResults::default);
    let mut generation = use_hook(|| CopyValue::new(0_u64));
    use_drop(move || pending.read().cancel());
    use_effect(use_reactive(
        (&source, &query, &debounce_ms),
        move |(source, query, debounce_ms)| {
            let previous = *pending.read();
            previous.cancel();
            pending.set(PendingSearch::default());
            let ticket = generation.with(|current| current.wrapping_add(1));
            generation.set(ticket);
            let (Some(source), Some(query)) = (source, query) else {
                results.set(SearchResults::default());
                return;
            };
            results.set(SearchResults {
                query: Some(query.clone()),
                rows: Vec::new(),
                is_busy: true,
            });
            let update = EventHandler::new(move |new_rows: Vec<BaseTypeaheadOption>| {
                if *generation.read() == ticket && results.peek().is_busy {
                    append_matches(&mut results.write().rows, new_rows);
                }
            });
            let mut finish = move |rows| {
                if *generation.read() == ticket {
                    let mut state = results.write();
                    append_matches(&mut state.rows, rows);
                    state.is_busy = false;
                }
            };
            let delay = if query.is_empty() { 0 } else { debounce_ms };
            let request = TokenizerSearchRequest { query, update };
            match source {
                TokenizerSearchSource::Local(search) => finish(search.call(request)),
                TokenizerSearchSource::Async(search) => {
                    let timer = (delay > 0).then(|| {
                        let timer = document::eval(include_str!("search_delay.js"));
                        let _ = timer.send(delay);
                        timer
                    });
                    let task = spawn(async move {
                        if let Some(mut timer) = timer
                            && !matches!(timer.recv::<bool>().await, Ok(true))
                        {
                            finish(Vec::new());
                            return;
                        }
                        finish(search.call(request).await);
                    });
                    pending.set(PendingSearch {
                        task: Some(task),
                        timer,
                    });
                }
            }
        },
    ));
    let state = results.read();
    if source.is_none() || query.is_none() {
        (Vec::new(), false)
    } else if state.query == query {
        (state.rows.clone(), state.is_busy)
    } else {
        (Vec::new(), true)
    }
}
