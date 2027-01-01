use std::any::Any;
use std::rc::Rc;

use dioxus::core::AttributeValue;
use dioxus::prelude::*;

use crate::utils::safe_url::{is_safe_url, sanitize_url};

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

    /// Reads the explicit text route, falling back to `href` only if absent.
    /// A structured route returns `None`; read it with [`Self::router_destination`].
    pub fn to(&self) -> Option<&str> {
        if self.router_destination().is_some() {
            return None;
        }
        self.attributes
            .iter()
            .rev()
            .find(|attribute| is_to(attribute.name))
            .and_then(to_text)
            .or(self.href.as_deref())
    }

    /// Supplies an application-owned structured route without copying its object.
    pub fn with_router_destination(mut self, destination: LinkRouterDestinationValue) -> Self {
        self.attributes.retain(|attribute| !is_to(attribute.name));
        self.attributes.push(destination.into_to_attribute());
        self
    }

    /// Reads the explicit application-owned route, if the effective `to` is one.
    pub fn router_destination(&self) -> Option<&LinkRouterDestinationValue> {
        let attribute = self
            .attributes
            .iter()
            .rev()
            .find(|attribute| is_to(attribute.name))?;
        let AttributeValue::Any(value) = &attribute.value else {
            return None;
        };
        value.as_any().downcast_ref()
    }

    /// Takes a structured route and removes `to` before native attributes are spread.
    /// When absent, leaves attributes unchanged so an adapter can call [`Self::take_to`].
    pub fn take_router_destination(&mut self) -> Option<LinkRouterDestinationValue> {
        let destination = self.router_destination()?.clone();
        self.attributes.retain(|attribute| !is_to(attribute.name));
        Some(destination)
    }

    /// Takes the resolved text route and removes `to` before spreading attributes.
    pub fn take_to(&mut self) -> Option<String> {
        let to = self.to().map(str::to_owned);
        self.attributes.retain(|attribute| !is_to(attribute.name));
        to
    }
}

pub(crate) fn is_to(name: &str) -> bool {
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

/// The navigation fields of an application-owned router object.
///
/// Expose the object's fields without serialization. Missing fields return
/// `None`; route-relative search, query, hash and state remain application data.
/// Rust field types rule out the source's non-string navigation fields. The
/// shared handoff checks every exposed field before a router receives the object.
pub trait LinkRouterDestination: Any {
    /// The route's pathname, if present.
    fn pathname(&self) -> Option<&str> {
        None
    }
    /// A complete URL stored in the object, if present.
    fn href(&self) -> Option<&str> {
        None
    }
    /// A protocol, with or without its trailing colon, if present.
    fn protocol(&self) -> Option<&str> {
        None
    }
    /// Host used when assembling a protocol URL, if present.
    fn host(&self) -> Option<&str> {
        None
    }
    /// Hostname used when `host` is absent or empty, if present.
    fn hostname(&self) -> Option<&str> {
        None
    }
}

/// Identity-preserving transport for a typed application router object.
///
/// Pass [`Self::into_to_attribute`] through a control's existing `attributes`
/// prop. Keep `href` as its canonical native URL. Custom adapters retrieve the
/// object with [`LinkRenderProps::take_router_destination`]; native anchors
/// omit it entirely. Clones retain the caller's original `Rc` allocation.
#[derive(Clone)]
pub struct LinkRouterDestinationValue(Rc<dyn LinkRouterDestination>);

impl PartialEq for LinkRouterDestinationValue {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl LinkRouterDestinationValue {
    /// Retain an application-owned route; navigation checks occur at handoff.
    pub fn new<T: LinkRouterDestination>(destination: Rc<T>) -> Self {
        Self(destination)
    }

    /// Borrow the original typed object, without converting or normalizing it.
    pub fn get<T: LinkRouterDestination>(&self) -> Option<&T> {
        let value: &dyn Any = self.0.as_ref();
        value.downcast_ref()
    }

    /// Supply this route through a link-like control's existing attribute channel.
    pub fn into_to_attribute(self) -> Attribute {
        Attribute::new("to", AttributeValue::any_value(self), None, false)
    }

    pub(super) fn is_safe(&self) -> bool {
        let destination = self.0.as_ref();
        let pathname = destination.pathname();
        let href = destination.href();
        let protocol = destination.protocol();
        let host = destination.host();
        let hostname = destination.hostname();
        if pathname.is_some_and(|value| !is_safe_url(value))
            || href.is_some_and(|value| !is_safe_url(value))
        {
            return false;
        }
        let Some(protocol) = protocol.filter(|value| !value.is_empty()) else {
            return true;
        };
        let Some(protocol) = sanitize_url(protocol) else {
            return false;
        };
        let prefix = if protocol.ends_with(':') {
            protocol
        } else {
            format!("{protocol}:")
        };
        let host = host
            .filter(|value| !value.is_empty())
            .or(hostname)
            .unwrap_or_default();
        let pathname = pathname.unwrap_or_default();
        is_safe_url(&prefix) && is_safe_url(&format!("{prefix}{host}{pathname}"))
    }
}
