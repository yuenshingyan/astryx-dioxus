use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;

use astryx_dioxus::{
    Collator, CollatorOptions, InternationalizationProvider, Table, TableBody, TableCell, TableRow,
    TableSortDirection, TableSortEntry, TableSortOwnership, TableSortValue,
    UseTableSortableStateConfig, use_collator, use_table_sortable_state,
};

// This test probe is not a published gallery recipe or an upstream template.
pub(super) fn is_requested() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|window| window.location().search().ok())
            .is_some_and(|query| query == "?use-collator-probe")
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

#[component]
pub(super) fn CollatorProbe() -> Element {
    let mut is_swedish = use_signal(|| true);
    let locale = if is_swedish() { "sv-SE" } else { "de-DE" };
    rsx! {
        button { id: "change-locale", r#type: "button", onclick: move |_| is_swedish.toggle(),
            "Change locale ({locale})"
        }
        InternationalizationProvider { locale: locale.to_owned(), SortProbe {} }
    }
}

#[component]
fn SortProbe() -> Element {
    let mut options = use_signal(|| None::<Rc<CollatorOptions>>);
    let mut rerenders = use_signal(|| 0_u32);
    let previous = use_hook(|| Rc::new(RefCell::new((None::<Rc<Collator>>, 0_u32))));
    let collator = use_collator(options());
    let generation = collator.as_ref().map_or(0, |collator| {
        let mut previous = previous.borrow_mut();
        if !previous
            .0
            .as_ref()
            .is_some_and(|old| Rc::ptr_eq(old, collator))
        {
            previous.0 = Some(Rc::clone(collator));
            previous.1 += 1;
        }
        previous.1
    });
    // Replacing the probe data refreshes Table's sorted rows when only the
    // custom comparator changes, per use_table_sortable_state's cache contract.
    let data = Rc::<[&str]>::from(["z", "item2", "ä", "item10"]);
    let mut config = UseTableSortableStateConfig::new(data, |label, _| TableSortValue::Text(label));
    config.ownership = TableSortOwnership::Uncontrolled {
        default_sort: vec![TableSortEntry {
            sort_key: "label".into(),
            direction: TableSortDirection::Ascending,
        }],
    };
    if let Ok(collator) = collator {
        config.comparators.insert(
            "label".into(),
            Rc::new(move |left, right| collator.compare(left, right)),
        );
    }
    let sorted = use_table_sortable_state(config).sorted_data;
    let count = rerenders();
    rsx! {
        button { id: "rerender", r#type: "button", onclick: move |_| rerenders += 1,
            "Rerender ({count})"
        }
        button { id: "numeric", r#type: "button", onclick: move |_| {
            options.set(Some(Rc::new(CollatorOptions { numeric: Some(true), ..Default::default() })));
        }, "Set numeric options" }
        button { id: "omit-options", r#type: "button", onclick: move |_| options.set(None),
            "Omit options"
        }
        output { id: "collator-generation", "{generation}" }
        div { id: "collator-table",
            Table { label: "Labels sorted with the provider collator",
                TableBody {
                    for label in sorted.iter().copied() {
                        TableRow { key: "{label}", TableCell { "{label}" } }
                    }
                }
            }
        }
    }
}
