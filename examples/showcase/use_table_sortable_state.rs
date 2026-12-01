use std::rc::Rc;

use dioxus::prelude::*;

use astryx_dioxus::{
    InternationalizationProvider, SpacingStep, Table, TableBody, TableCell, TableCellScope,
    TableHeader, TableHeaderCell, TableRow, TableSortDirection, TableSortEntry,
    TableSortHeaderCell, TableSortOwnership, TableSortValue, Text, TextColor, TextType,
    UseTableSortableStateConfig, VStack, use_table_sortable, use_table_sortable_state,
};

type Order = (&'static str, &'static str, u16);

const ORDERS: [Order; 7] = [
    ("1042", "Chen", 85),
    ("1043", "Ana", 120),
    ("1044", "Ben", 40),
    ("1045", "Ana", 35),
    ("1046", "Chen", 15),
    ("1047", "Ben", 210),
    ("1048", "Ana", 60),
];

#[component]
pub(super) fn MultiSortOrders() -> Element {
    let data = use_hook(|| Rc::<[Order]>::from(ORDERS));
    let mut config = UseTableSortableStateConfig::new(data, |order, key| match key {
        "customer" => TableSortValue::Text(order.1),
        "total" => TableSortValue::Number(f64::from(order.2)),
        _ => TableSortValue::Missing,
    });
    config.is_multi_sort_enabled = true;
    let result = use_table_sortable_state(config);
    let sortable = use_table_sortable(result.sort_config);
    let summary = if result.sort.is_empty() {
        "none".to_owned()
    } else {
        result
            .sort
            .iter()
            .map(|entry| format!("{} {}", entry.sort_key, entry.direction.as_str()))
            .collect::<Vec<_>>()
            .join(", then ")
    };
    rsx! {
        section { id: "table-multi-sort-orders",
            h3 { "useTableSortableState — Multi-Sort Orders" }
            VStack { gap: SpacingStep::Three,
                Text { id: "table-order-sort", text_type: TextType::SUPPORTING, color: TextColor::SECONDARY,
                    "Sorted by: {summary}"
                }
                Table { label: "Orders",
                    TableHeader {
                        TableRow {
                            TableHeaderCell { scope: TableCellScope::Column, "Order" }
                            TableSortHeaderCell { sortable: sortable.clone(), sort_key: "customer", "Customer" }
                            TableSortHeaderCell { sortable, sort_key: "total", is_end_aligned: true, "Total ($)" }
                        }
                    }
                    TableBody {
                        for (id, customer, total) in result.sorted_data.iter().copied() {
                            TableRow { key: "{id}",
                                TableCell { "{id}" }
                                TableCell { "{customer}" }
                                TableCell { style: "text-align:end".to_owned(), "{total}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub(super) fn LocaleSortableExample() -> Element {
    let mut locale = use_signal(|| "sv-SE");
    let current = locale();
    rsx! {
        section { id: "table-sort-locale",
            h3 { "Sorting with the provider locale" }
            button { r#type: "button", onclick: move |_| locale.set(if current == "sv-SE" { "de-DE" } else { "sv-SE" }),
                "Change locale ({current})"
            }
            InternationalizationProvider { locale: current.to_owned(), LocaleSortableTable {} }
        }
    }
}

#[component]
fn LocaleSortableTable() -> Element {
    let data = use_hook(|| Rc::<[&'static str]>::from(["z", "ä", "Item 10", "Item 2"]));
    let mut config = UseTableSortableStateConfig::new(data, |label, _| TableSortValue::Text(label));
    config.ownership = TableSortOwnership::Uncontrolled {
        default_sort: vec![TableSortEntry {
            sort_key: "label".into(),
            direction: TableSortDirection::Ascending,
        }],
    };
    let result = use_table_sortable_state(config);
    let sortable = use_table_sortable(result.sort_config);
    rsx! {
        Table { label: "Localized labels",
            TableHeader { TableRow { TableSortHeaderCell { sortable, sort_key: "label", "Label" } } }
            TableBody {
                for label in result.sorted_data.iter().copied() {
                    TableRow { key: "{label}", TableCell { "{label}" } }
                }
            }
        }
    }
}
