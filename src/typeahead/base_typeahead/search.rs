use std::cell::Cell;
use std::collections::HashSet;
use std::rc::Rc;

use dioxus::core::Task;
use dioxus::prelude::*;

use crate::typeahead::{
    TypeaheadOption, TypeaheadSearchContext, TypeaheadSearchResult, TypeaheadSearchSource,
};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(in crate::typeahead) enum SearchPhase {
    #[default]
    Idle,
    Debouncing,
    Busy,
    Settled,
}

#[derive(Clone, Default)]
pub(in crate::typeahead) struct SearchAnswer {
    pub items: Vec<TypeaheadOption>,
    pub phase: SearchPhase,
}

#[derive(Clone, Copy)]
pub(in crate::typeahead) struct SearchState {
    pub answer: Signal<SearchAnswer>,
    request: Signal<Option<Request>>,
}

#[derive(Clone)]
struct Request {
    is_current: Rc<Cell<bool>>,
    task: Rc<Cell<Option<Task>>>,
}

impl Request {
    fn cancel(self) {
        self.is_current.set(false);
        if let Some(task) = self.task.take() {
            task.cancel();
        }
    }
}

struct DebounceTimer(document::Eval);

impl Drop for DebounceTimer {
    fn drop(&mut self) {
        let _ = self.0.send(());
    }
}

impl SearchState {
    pub fn cancel(mut self) {
        if let Some(request) = self.request.take() {
            request.cancel();
        }
        self.answer.set(SearchAnswer::default());
    }

    pub fn start(
        mut self,
        source: TypeaheadSearchSource,
        query: Option<String>,
        debounce_ms: u32,
        max_items: usize,
    ) {
        self.cancel();
        let request = Request {
            is_current: Rc::new(Cell::new(true)),
            task: Rc::new(Cell::new(None)),
        };
        self.request.set(Some(request.clone()));
        let is_current = request.is_current.clone();
        let run = move || {
            let current = is_current.clone();
            let context = TypeaheadSearchContext(Rc::new(move |items| {
                if current.get() && !items.is_empty() {
                    append_items(self.answer, items, max_items);
                }
            }));
            let result = match (source, query) {
                (TypeaheadSearchSource::Local(options), None) => {
                    TypeaheadSearchResult::Ready(options)
                }
                (TypeaheadSearchSource::Local(options), Some(query)) => {
                    let needle = query.to_lowercase();
                    TypeaheadSearchResult::Ready(
                        options
                            .into_iter()
                            .filter(|item| item.label.to_lowercase().contains(&needle))
                            .collect(),
                    )
                }
                (TypeaheadSearchSource::Custom { bootstrap, .. }, None) => bootstrap.map_or_else(
                    || TypeaheadSearchResult::Ready(Vec::new()),
                    |bootstrap| bootstrap.call(()),
                ),
                (TypeaheadSearchSource::Custom { search, .. }, Some(query)) => {
                    search.call((query, context))
                }
            };
            (result, is_current)
        };
        let finish = move |items, is_current: Rc<Cell<bool>>| {
            if is_current.replace(false) {
                append_items(self.answer, items, max_items);
                let mut answer = self.answer;
                answer.write().phase = SearchPhase::Settled;
            }
        };
        if debounce_ms == 0 {
            let (result, is_current) = run();
            match result {
                TypeaheadSearchResult::Ready(items) => finish(items, is_current),
                TypeaheadSearchResult::Pending(future) if is_current.get() => {
                    self.answer.write().phase = SearchPhase::Busy;
                    request.task.set(Some(spawn(async move {
                        finish(future.await, is_current);
                    })));
                }
                TypeaheadSearchResult::Pending(_) => {}
            }
        } else {
            self.answer.write().phase = SearchPhase::Debouncing;
            request.task.set(Some(spawn(async move {
                let timer = DebounceTimer(document::eval(include_str!("debounce.js")));
                let _ = timer.0.send(debounce_ms);
                let _ = timer.0.join::<()>().await;
                drop(timer);
                let (result, is_current) = run();
                match result {
                    TypeaheadSearchResult::Ready(items) => finish(items, is_current),
                    TypeaheadSearchResult::Pending(future) if is_current.get() => {
                        self.answer.write().phase = SearchPhase::Busy;
                        finish(future.await, is_current);
                    }
                    TypeaheadSearchResult::Pending(_) => {}
                }
            })));
        }
    }
}

pub(in crate::typeahead) fn use_search_state() -> SearchState {
    let state = SearchState {
        answer: use_signal(SearchAnswer::default),
        request: use_signal(|| None::<Request>),
    };
    use_drop(move || {
        if let Some(request) = state.request.peek().clone() {
            request.cancel();
        }
    });
    state
}

fn append_items(mut answer: Signal<SearchAnswer>, items: Vec<TypeaheadOption>, max_items: usize) {
    let mut answer = answer.write();
    let available = max_items.saturating_sub(answer.items.len());
    let mut ids: HashSet<_> = answer.items.iter().map(|item| item.id.clone()).collect();
    answer.items.extend(
        items
            .into_iter()
            .filter(|item| ids.insert(item.id.clone()))
            .take(available),
    );
}
