use std::future::Future;
use std::pin::Pin;

use dioxus::document::Eval;
use dioxus::prelude::*;

use astryx_dioxus::{
    Avatar, AvatarSize, Card, Pagination, PaginationDisplay, PaginationSize, PaginationVariant,
    PaginationWithOptions, SpacingStep, Table, TableBody, TableCell, TableHeader, TableHeaderCell,
    TableRow,
};

#[component]
pub(super) fn PaginationExamples() -> Element {
    let mut page = use_signal(|| 7);
    let mut edge_page = use_signal(|| 1);
    let mut compact_page = use_signal(|| 1);
    rsx! {
        section { id: "pagination-examples",
            h2 { "Pagination" }
            h3 { "Pages — middle window" }
            Pagination { page: page(), total_pages: 12, on_change: move |next| page.set(next) }
            h3 { "Pages — first page" }
            Pagination { label: "Pagination from the first page", page: edge_page(), total_pages: 8,
                on_change: move |next| edge_page.set(next) }
            h3 { "Compact" }
            Pagination { label: "Compact pagination", page: compact_page(), total_pages: 3,
                variant: PaginationVariant::Compact, on_change: move |next| compact_page.set(next) }
            PaginationDotsCarousel {}
            PaginationPageSize {}
            PaginationVariants {}
            PaginationWithTable {}
            PaginationClosureContracts {}
            PaginationTransitionContract {}
        }
    }
}

#[component]
fn PaginationDotsCarousel() -> Element {
    const REVIEWS: [(&str, &str, usize, &str); 4] = [
        (
            "Jeannie Grant",
            "June 01, 2025",
            5,
            "A thorough report was done on our financial situation. Better deals were found and processed on our behalf, which took a lot of stress away.",
        ),
        (
            "Derval Russell",
            "November 09, 2025",
            5,
            "I have been a client for 8 years now and have always found the advice provided excellent. They take the time to explain things clearly.",
        ),
        (
            "Claire Dawson",
            "October 15, 2025",
            5,
            "Constantly professional and concise. Our mortgage process was smooth from start to finish thanks to their dedicated team.",
        ),
        (
            "Marcus Webb",
            "September 22, 2025",
            4,
            "Great service overall. The team was responsive and knowledgeable. Would definitely recommend to anyone looking for solid financial advice.",
        ),
    ];
    let mut page = use_signal(|| 1u32);
    let (name, date, stars, quote) = REVIEWS[page() as usize - 1];
    let rating = "★".repeat(stars);
    rsx! {
        section { style: "max-inline-size:480px",
            h3 { "Pagination — Dots Carousel" }
            Card { padding: SpacingStep::Five,
                span { role: "img", "aria-label": "{stars} out of 5 stars", style: "color:var(--color-text-warning)", "{rating}" }
                p { "{quote}" }
                div { style: "display:flex;align-items:center;gap:var(--spacing-3)",
                    Avatar { name, size: AvatarSize::Medium }
                    div { strong { "{name}" } br {} span { "{date}" } }
                }
            }
            div { style: "display:flex;justify-content:center;padding-block-start:var(--spacing-1)",
                PaginationWithOptions { page: page(), total_pages: REVIEWS.len() as u32,
                    variant: PaginationDisplay::Dots, label: "Review pages", on_change: move |next| page.set(next),
                }
            }
        }
    }
}

#[component]
fn PaginationPageSize() -> Element {
    let mut page = use_signal(|| 1u32);
    let mut page_size = use_signal(|| 10u32);
    rsx! {
        section { style: "max-inline-size:500px",
            h3 { "Pagination — Page Size Selector" }
            h4 { "Transactions" }
            PaginationDemoTable { label: "Transactions", headings: ["Date", "Description", "Amount"], rows: vec![
                ("Apr 18", "Payment received", "$2,450.00"),
                ("Apr 15", "Subscription renewal", "$99.00"),
                ("Apr 12", "Refund issued", "-$180.00"),
                ("Apr 10", "Invoice paid", "$1,200.00"),
            ] }
            div { style: "padding-block-start:var(--spacing-2)",
                PaginationWithOptions { page: page(), total_items: 350, page_size: f64::from(page_size()),
                    page_size_options: vec![10, 25, 50, 100], variant: PaginationDisplay::Count,
                    label: "Transaction pages", class: "astryx-pagination--transactions-demo",
                    on_change: move |next| page.set(next),
                    on_page_size_change: move |next| page_size.set(next),
                }
            }
        }
    }
}

#[component]
fn PaginationVariants() -> Element {
    let mut dots = use_signal(|| 3);
    let mut compact = use_signal(|| 5);
    let mut count = use_signal(|| 2);
    let mut pages = use_signal(|| 3);
    let mut input = use_signal(|| 1);
    let mut none = use_signal(|| 1);
    rsx! {
        section {
            h3 { "Pagination — Variants" }
            div { style: "display:flex;flex-direction:column;align-items:center;gap:var(--spacing-5)",
                PaginationWithOptions { page: dots(), total_pages: 8, variant: PaginationDisplay::Dots,
                    label: "Dots pagination", on_change: move |next| dots.set(next) }
                PaginationWithOptions { page: compact(), total_pages: 10, variant: PaginationDisplay::Compact,
                    label: "Compact variant", on_change: move |next| compact.set(next) }
                PaginationWithOptions { page: count(), total_items: 200, page_size: 20.0, variant: PaginationDisplay::Count,
                    label: "Count pagination", on_change: move |next| count.set(next) }
                PaginationWithOptions { page: pages(), total_items: 200,
                    label: "Pages pagination", on_change: move |next| pages.set(next) }
                PaginationWithOptions { page: input(), total_pages: 10, variant: PaginationDisplay::Input,
                    label: "Input pagination", on_change: move |next| input.set(next) }
                PaginationWithOptions { page: none(), has_more: none() < 3, variant: PaginationDisplay::None,
                    label: "Cursor pagination", on_change: move |next| none.set(next) }
            }
        }
    }
}

#[component]
fn PaginationWithTable() -> Element {
    const PAGE_SIZE: u32 = 4;
    const PEOPLE: [(&str, &str, &str); 12] = [
        ("Olivia Chen", "Engineer", "Active"),
        ("Marcus Rivera", "Designer", "Active"),
        ("Aisha Patel", "Marketing", "Invited"),
        ("James Okafor", "Engineer", "Active"),
        ("Sofia Nguyen", "Sales", "Active"),
        ("Liam Johansson", "Engineer", "Inactive"),
        ("Elena Kowalski", "Designer", "Active"),
        ("David Kim", "Marketing", "Active"),
        ("Priya Sharma", "Sales", "Invited"),
        ("Noah Tanaka", "Engineer", "Active"),
        ("Fatima Al-Rashid", "Designer", "Active"),
        ("Carlos Mendez", "Marketing", "Inactive"),
    ];
    let mut page = use_signal(|| 1u32);
    let start = (page() - 1) * PAGE_SIZE;
    let rows = PEOPLE[start as usize..(start + PAGE_SIZE) as usize].to_vec();
    rsx! {
        section { style: "max-inline-size:500px",
            h3 { "Pagination — With Table" }
            PaginationDemoTable { label: "People", headings: ["Name", "Role", "Status"], rows }
            div { style: "display:flex;justify-content:center;padding-block-start:var(--spacing-2)",
                PaginationWithOptions { page: page(), total_items: PEOPLE.len() as u32, page_size: f64::from(PAGE_SIZE),
                    variant: PaginationDisplay::Count, size: PaginationSize::Small, label: "People pages",
                    on_change: move |next| page.set(next),
                }
            }
        }
    }
}

// Keep callback effects observable independently of whether the caller accepts a request.
#[component]
fn PaginationClosureContracts() -> Element {
    let mut page = use_signal(|| 4u32);
    let mut page_size = use_signal(|| 10u32);
    let mut should_accept = use_signal(|| false);
    let mut events = use_signal(Vec::<String>::new);
    let event_text = events.read().join(",");
    rsx! {
        section { id: "pagination-closure-contracts",
            h3 { "Pagination — Controlled contract" }
            button { r#type: "button", onclick: move |_| should_accept.toggle(),
                "data-accepting": should_accept().to_string(), "Toggle caller acceptance"
            }
            button { r#type: "button", onclick: move |_| page.set(2), "Set caller page to 2" }
            output { id: "pagination-closure-events", "{event_text}" }
            PaginationWithOptions {
                label: "Controlled contract", page: page(), total_items: 95, total_pages: 1,
                page_size: f64::from(page_size()), page_size_options: vec![3, 17, 41],
                variant: PaginationDisplay::Count,
                on_page_size_change: move |next| {
                    events.write().push(format!("size:{next}"));
                    page_size.set(next);
                },
                on_change: move |next| {
                    events.write().push(format!("page:{next}"));
                    if should_accept() { page.set(next); }
                },
            }
            for (name, variant) in [
                ("pages", PaginationDisplay::Pages),
                ("count", PaginationDisplay::Count),
                ("compact", PaginationDisplay::Compact),
                ("dots", PaginationDisplay::Dots),
                ("input", PaginationDisplay::Input),
                ("none", PaginationDisplay::None),
            ] {
                PaginationWithOptions {
                    key: "{name}", label: "Disabled {name}", page: 4, total_pages: 10,
                    total_items: 95, variant, is_disabled: true, size: PaginationSize::Small,
                    page_size_options: vec![3, 17, 41],
                    on_change: move |next| events.write().push(format!("disabled:{next}")),
                    on_page_size_change: move |next| events.write().push(format!("disabled-size:{next}")),
                }
            }
        }
    }
}

// A manually released boundary makes overlapping loading actions deterministic and offline.
#[component]
fn PaginationTransitionContract() -> Element {
    let mut page = use_signal(|| 1u32);
    let mut requests = use_signal(Vec::<Eval>::new);
    let mut events = use_signal(String::new);
    use_drop(move || {
        if let Ok(requests) = requests.try_peek() {
            for request in requests.iter() {
                let _ = request.send(false);
            }
        }
    });
    rsx! {
        section { id: "pagination-transition-contract",
            h3 { "Pagination — Transition contract" }
            p { id: "pagination-transition-content", "Controlled content page {page}" }
            PaginationWithOptions {
                page: page(), total_pages: 4, variant: PaginationDisplay::Compact,
                on_change: move |next| {
                    page.set(next);
                    events.write().push_str(&format!("change:{next};"));
                },
                change_action: move |next| -> Pin<Box<dyn Future<Output = ()>>> {
                    events.write().push_str(&format!("action:{next};"));
                    Box::pin(async move {
                        let request = document::eval("await dioxus.recv();");
                        requests.write().push(request);
                        let _ = request.await;
                        events.write().push_str(&format!("settled:{next};"));
                    })
                },
            }
            button { id: "pagination-finish-action", r#type: "button", disabled: requests.read().is_empty(),
                onclick: move |_| {
                    let mut requests = requests.write();
                    if !requests.is_empty() {
                        let _ = requests.remove(0).send(true);
                    }
                },
                "Finish oldest page action"
            }
            output { id: "pagination-transition-events", "{events}" }
        }
    }
}

#[component]
fn PaginationDemoTable(
    label: String,
    headings: [&'static str; 3],
    rows: Vec<(&'static str, &'static str, &'static str)>,
) -> Element {
    rsx! {
        Table { label,
            TableHeader {
                TableRow {
                    for heading in headings { TableHeaderCell { key: "{heading}", "{heading}" } }
                }
            }
            TableBody {
                for (first, second, third) in rows {
                    TableRow { key: "{first}",
                        TableCell { "{first}" }
                        TableCell { "{second}" }
                        TableCell { "{third}" }
                    }
                }
            }
        }
    }
}
