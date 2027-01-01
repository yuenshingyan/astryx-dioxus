// Adapted from Astryx Layer/layerSurfacePress.ts. See THIRD_PARTY_NOTICES.md.
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Object, Reflect, Symbol, WeakMap, WeakSet};
use web_sys::{Document, Element};

const SURFACES_KEY: &str = "astryx.dioxus.layer-surface-press";
const OWNERS_KEY: &str = "astryx.dioxus.layer-surface-owner";
const LEASES_KEY: &str = "astryx.dioxus.layer-surface-owner-lease";

type SurfaceOwners = WeakMap<Element, Element>;
type SurfaceLeases = WeakMap<Element, Object>;

/// A self-contained popover must not adopt its enclosing popover's surface.
#[derive(Clone, Copy)]
pub(crate) enum LayerSurfaceScope {
    ElementOnly,
    IncludePopoverParent,
}

/// The activation lifetime of a surface's portal owner, not its surface identity.
#[must_use = "retain the lease while the layer is open"]
pub(crate) struct LayerSurfaceLease(Option<OwnerLease>);

struct OwnerLease {
    owners: SurfaceOwners,
    leases: SurfaceLeases,
    nodes: [Option<Element>; 2],
    anchor: Element,
    token: Object,
}

impl Drop for LayerSurfaceLease {
    fn drop(&mut self) {
        let Some(lease) = &self.0 else { return };
        for node in lease.nodes.iter().flatten() {
            if lease.leases.get_checked(node).as_ref() == Some(&lease.token) {
                lease.leases.delete(node);
                if lease.owners.get_checked(node).as_ref() == Some(&lease.anchor) {
                    lease.owners.delete(node);
                }
            }
        }
    }
}

/// Registers weak surface identity and optionally leases the logical trigger owner.
/// The latest owner wins on a shared surface; a superseded lease cannot clear it.
/// Dropping a lease clears only its owner entries, including a parent captured
/// before the surface was reparented. The weak surface marks outlive the lease.
pub(crate) fn register_layer_surface(
    element: &Element,
    anchor: Option<&Element>,
    scope: LayerSurfaceScope,
) -> Option<LayerSurfaceLease> {
    let document = element.owner_document()?;
    let surfaces = get_or_create(&document, SURFACES_KEY, WeakSet::<Element>::new_typed)?;
    let parent = match scope {
        LayerSurfaceScope::ElementOnly => None,
        LayerSurfaceScope::IncludePopoverParent => element
            .parent_element()
            .filter(|parent| parent.has_attribute("popover")),
    };
    let nodes = [Some(element.clone()), parent];
    for node in nodes.iter().flatten() {
        surfaces.add(node);
    }
    let Some(anchor) = anchor else {
        return Some(LayerSurfaceLease(None));
    };
    let owners = get_or_create(&document, OWNERS_KEY, SurfaceOwners::new_typed)?;
    let leases = get_or_create(&document, LEASES_KEY, SurfaceLeases::new_typed)?;
    let token = Object::new();
    for node in nodes.iter().flatten() {
        owners.set(node, anchor);
        leases.set(node, &token);
    }
    Some(LayerSurfaceLease(Some(OwnerLease {
        owners,
        leases,
        nodes,
        anchor: anchor.clone(),
        token,
    })))
}

/// Returns whether the given element has been registered as a native layer surface.
pub(crate) fn is_layer_surface(element: &Element) -> bool {
    element
        .owner_document()
        .and_then(|document| document_slot(&document, SURFACES_KEY).ok())
        .and_then(|value| value.dyn_into::<WeakSet<Element>>().ok())
        .is_some_and(|surfaces| surfaces.has(element))
}

/// Looks up the current logical trigger of a registered portal surface.
pub(crate) fn layer_surface_owner(element: &Element) -> Option<Element> {
    let document = element.owner_document()?;
    document_slot(&document, OWNERS_KEY)
        .ok()?
        .dyn_into::<SurfaceOwners>()
        .ok()?
        .get_checked(element)
}

fn document_slot(document: &Document, key: &str) -> Result<JsValue, JsValue> {
    Reflect::get(document.as_ref(), Symbol::for_(key).as_ref())
}

fn get_or_create<T: JsCast>(
    document: &Document,
    key: &str,
    create: impl FnOnce() -> T,
) -> Option<T> {
    let key = Symbol::for_(key);
    let current = Reflect::get(document.as_ref(), key.as_ref()).ok()?;
    if !current.is_null() && !current.is_undefined() {
        return current.dyn_into().ok();
    }
    let value = create();
    Reflect::set(document.as_ref(), key.as_ref(), value.as_ref())
        .ok()?
        .then_some(value)
}
