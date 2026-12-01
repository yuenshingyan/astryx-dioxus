use dioxus::prelude::*;

pub(super) const DEFAULT_LIST_LABEL: &str = "Commands";

/// Scrollable standalone command results. Compose items, groups, or empty-state
/// content as children; the caller owns selection and keyboard navigation.
/// `CommandPalette` renders its own results surface.
#[component]
pub fn CommandPaletteList(
    /// Results within the listbox.
    children: Element,
    /// Accessible name for the results.
    #[props(default = DEFAULT_LIST_LABEL.to_owned())]
    label: String,
    /// Additional root classes.
    #[props(default)]
    class: String,
    /// Inline root styles.
    #[props(default)]
    style: Option<String>,
    /// Native root attributes, including the listbox ID and mount events.
    #[props(extends = div, extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    rsx! { CommandPaletteListSurface { label: Some(label), class, style, attributes, {children} } }
}

// The palette keeps this same surface when its input has no options to control.
#[component]
pub(super) fn CommandPaletteListSurface(
    children: Element,
    label: Option<String>,
    #[props(default)] class: String,
    #[props(default)] style: Option<String>,
    #[props(extends = div, extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let role = label.as_ref().map(|_| "listbox");
    let attributes: Vec<_> = attributes
        .into_iter()
        .filter(|attr| !matches!(attr.name, "role" | "aria-label"))
        .collect();
    let class = if class.is_empty() {
        "astryx-command-palette-list".to_owned()
    } else {
        format!("astryx-command-palette-list {class}")
    };
    rsx! { div { class, style, role, "aria-label": label, ..attributes, {children} } }
}
