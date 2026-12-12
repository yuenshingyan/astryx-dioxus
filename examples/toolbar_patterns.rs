//! Offline Toolbar arrangements derived from the pinned catalog templates.
use self::patterns::ToolbarPatterns;

#[path = "toolbar_patterns/component.rs"]
mod patterns;

fn main() {
    dioxus::launch(ToolbarPatterns);
}
