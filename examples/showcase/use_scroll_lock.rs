use dioxus::prelude::*;

use astryx_dioxus::{
    Button, ButtonVariant, Dialog, DialogPurpose, DialogVariant, Link, SpacingStep,
    StackCrossAlignment, VStack, use_scroll_lock,
};

const MENU_ITEMS: [(&str, &str); 4] = [
    ("Products", "scroll-lock-menu-products"),
    ("Pricing", "scroll-lock-menu-pricing"),
    ("Customers", "scroll-lock-menu-customers"),
    ("Support", "scroll-lock-menu-support"),
];

#[component]
pub(super) fn UseScrollLockExamples() -> Element {
    let mut is_open = use_signal(|| false);
    use_scroll_lock(is_open());

    rsx! {
        section { id: "use-scroll-lock-examples",
            h2 { "useScrollLock — Full-screen Mobile Menu" }
            Button { id: "scroll-lock-menu-trigger", label: "Menu", aria_haspopup: "dialog",
                onclick: move |_| is_open.set(true),
            }
            Dialog {
                id: "scroll-lock-menu", label: "Menu", variant: DialogVariant::Fullscreen,
                purpose: DialogPurpose::Form, is_open: is_open(),
                on_open_change: move |next| is_open.set(next),
                nav { aria_label: "Site menu",
                    VStack { gap: SpacingStep::Four, h_align: StackCrossAlignment::Start,
                        Button { label: "Close menu", variant: ButtonVariant::Secondary,
                            onclick: move |_| is_open.set(false),
                        }
                        for (label, id) in MENU_ITEMS {
                            Link { key: "{id}", href: format!("#{id}"),
                                onclick: move |_| is_open.set(false),
                                "{label}"
                            }
                        }
                    }
                }
            }
            for (label, id) in MENU_ITEMS {
                h3 { key: "{id}", id, "{label}" }
            }
        }
    }
}
