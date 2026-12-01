use dioxus::core::AttributeValue;
use dioxus::prelude::*;

/// Native link-root contract shared by router adapters and link-like controls.
///
/// Forward native properties, attributes, handlers, and children to one focusable
/// link root. Preserve modified clicks and normal browser navigation.
#[derive(Clone, PartialEq)]
pub struct LinkRenderProps {
    /// Destination, if present. Inherited link roles can render without a URL.
    pub href: Option<String>,
    pub target: Option<String>,
    pub rel: Option<String>,
    pub attributes: Vec<Attribute>,
    pub onclick: EventHandler<MouseEvent>,
    pub onkeydown: EventHandler<KeyboardEvent>,
    pub onmounted: EventHandler<MountedEvent>,
    pub children: Element,
}

impl LinkRenderProps {
    /// Supplies an explicit string route for a checked link. Native anchors do not use it.
    pub fn with_to(mut self, to: impl Into<String>) -> Self {
        self.attributes.retain(|attribute| !is_to(attribute.name));
        self.attributes
            .push(Attribute::new("to", to.into(), None, false));
        self
    }

    /// Reads the explicit router destination, falling back to `href` only if absent.
    pub fn to(&self) -> Option<&str> {
        self.attributes
            .iter()
            .rev()
            .find(|attribute| is_to(attribute.name))
            .and_then(to_text)
            .or(self.href.as_deref())
    }

    /// Takes the resolved router destination and removes `to` before spreading attributes.
    pub fn take_to(&mut self) -> Option<String> {
        let to = self.to().map(str::to_owned);
        self.attributes.retain(|attribute| !is_to(attribute.name));
        to
    }
}

pub(super) fn is_to(name: &str) -> bool {
    name.eq_ignore_ascii_case("to")
}

fn to_text(attribute: &Attribute) -> Option<&str> {
    if let AttributeValue::Text(value) = &attribute.value {
        Some(value)
    } else {
        None
    }
}

/// Application-supplied link component, used unless a control overrides it.
pub type LinkComponentType = Callback<LinkRenderProps, Element>;
