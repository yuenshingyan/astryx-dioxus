use dioxus::prelude::*;

use astryx_dioxus::{InputGroup, InputGroupText};

// TextInput does not yet have an InputGroup rendering mode. Keep the native
// control styling local to these examples; the group and addons are real.
const DEMO_STYLES: &str = r#"
#input-group-text-examples .astryx-input-group > input {
  flex: 1;
  min-inline-size: 0;
  margin-inline-start: calc(-1 * var(--border-width));
  padding-inline: var(--spacing-2);
  border: var(--border-width) solid var(--color-border-emphasized);
  border-radius: 0;
  color: var(--color-text-primary);
  background: var(--color-background-surface);
  font: inherit;
}
#input-group-text-examples .astryx-input-group > input:last-child {
  border-start-end-radius: var(--radius-element);
  border-end-end-radius: var(--radius-element);
}
#input-group-text-examples .astryx-input-group > input:focus-visible {
  z-index: 2;
}
"#;

#[component]
fn DemoInput(label: &'static str, placeholder: &'static str) -> Element {
    let mut value = use_signal(String::new);
    rsx! {
        input { "aria-label": label, placeholder, value: value(), oninput: move |event| value.set(event.value()) }
    }
}

#[component]
pub(super) fn InputGroupTextExamples() -> Element {
    rsx! {
        section { id: "input-group-text-examples", "data-astryx-theme": "neutral",
            style { {DEMO_STYLES} }
            h2 { "InputGroupText" }
            div { style: "display:grid;gap:var(--spacing-4);max-inline-size:400px",
                h3 { "InputGroup — Basic" }
                div { style: "max-inline-size:320px",
                    InputGroup { id: "input-group-text-basic", label: "Price",
                        InputGroupText { "$" }
                        DemoInput { label: "Amount in US dollars", placeholder: "0.00" }
                        InputGroupText { "USD" }
                    }
                }
                h3 { "InputGroup" }
                InputGroup { label: "Price",
                    InputGroupText { "$" }
                    DemoInput { label: "Amount in US dollars", placeholder: "0.00" }
                }
                InputGroup { label: "Website",
                    InputGroupText { "https://" }
                    DemoInput { label: "Website domain name", placeholder: "example" }
                    InputGroupText { ".com" }
                }
                h3 { "RTL layout" }
                div { dir: "rtl", style: "display:grid;gap:var(--spacing-4)",
                    InputGroup { id: "input-group-text-rtl-url", dir: "ltr", label: "Website",
                        InputGroupText { "https://" }
                        DemoInput { label: "Website domain name", placeholder: "example" }
                        InputGroupText { ".com" }
                    }
                    InputGroup { id: "input-group-text-rtl-protocol", label: "الموقع الإلكتروني", lang: "ar",
                        InputGroupText { "https://" }
                        DemoInput { label: "اسم نطاق الموقع", placeholder: "example" }
                        InputGroupText { ".com" }
                    }
                    InputGroup { id: "input-group-text-rtl", label: "السعر", lang: "ar",
                        InputGroupText { "السعر" }
                        DemoInput { label: "المبلغ بالدولار الأمريكي", placeholder: "0.00" }
                        InputGroupText { "USD" }
                    }
                }
                h3 { "Mixed-direction content" }
                InputGroup { id: "input-group-text-mixed", dir: "rtl", lang: "ar", label: "الخطة",
                    InputGroupText {
                        span { dir: "rtl", "الخطة ", bdi { dir: "ltr", "+3 seats" } }
                    }
                    DemoInput { label: "عدد المقاعد الإضافية", placeholder: "0" }
                }
                h3 { "Decorative icon and unit" }
                InputGroup { id: "input-group-text-weight", label: "Package",
                    InputGroupText {
                        svg { width: "16", height: "16", view_box: "0 0 16 16",
                            fill: "none", stroke: "currentColor", "aria-hidden": "true", "focusable": "false",
                            path { d: "M2 5 8 2l6 3v6l-6 3-6-3Zm0 0 6 3 6-3M8 8v6" }
                        }
                    }
                    DemoInput { label: "Weight in kilograms", placeholder: "0.0" }
                    InputGroupText { "kg" }
                }
            }
        }
    }
}
