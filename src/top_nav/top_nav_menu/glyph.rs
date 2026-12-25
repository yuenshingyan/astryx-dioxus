//! Preserve the published TopNavMenu plain-SVG rotation boundary.

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{Element, Node};

const OWNER: &str = "__astryxTopNavGlyphOwner";
const PLAIN_SVG: &str = "data-plain-svg";

#[wasm_bindgen]
extern "C" {
    type GlyphObserver;

    #[wasm_bindgen(method, structural, catch)]
    fn observe(this: &GlyphObserver, target: &Node, options: &Object) -> Result<(), JsValue>;

    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &GlyphObserver);
}

pub(super) struct GlyphLease {
    _state: Rc<GlyphState>,
    observer: GlyphObserver,
    _callback: Closure<dyn Fn()>,
}

struct GlyphState {
    trigger: Element,
    token: Object,
    marked: RefCell<Option<Element>>,
}

impl GlyphState {
    fn is_owner(&self) -> bool {
        Reflect::get(self.trigger.as_ref(), &OWNER.into())
            .is_ok_and(|owner| Object::is(&owner, self.token.as_ref()))
    }

    fn update(&self) {
        if !self.is_owner() {
            return;
        }
        let chevron = self
            .trigger
            .query_selector(".astryx-top-nav-menu__chevron")
            .ok()
            .flatten();
        let previous = self.marked.replace(chevron.clone());
        if let Some(previous) = previous.filter(|previous| Some(previous) != chevron.as_ref()) {
            let _ = previous.remove_attribute(PLAIN_SVG);
        }
        let Some(chevron) = chevron else { return };
        let Some(glyph) = chevron.query_selector(".astryx-icon__glyph").ok().flatten() else {
            let _ = chevron.remove_attribute(PLAIN_SVG);
            return;
        };
        let nodes = glyph.child_nodes();
        let mut content = (0..nodes.length())
            .filter_map(|index| nodes.item(index))
            .filter(|node| {
                node.node_type() != Node::COMMENT_NODE
                    && !(node.node_type() == Node::TEXT_NODE
                        && node
                            .text_content()
                            .is_none_or(|text| text.trim().is_empty()))
            });
        let first = content.next();
        let is_plain = content.next().is_none()
            && first.is_some_and(|node| {
                if node.node_type() != Node::ELEMENT_NODE {
                    return false;
                }
                let element: Element = node.unchecked_into();
                element.namespace_uri().as_deref() == Some("http://www.w3.org/2000/svg")
                    && element.local_name() == "svg"
                    && !element.has_attribute("style")
                    && !element.has_attribute("class")
            });
        if is_plain {
            let _ = chevron.set_attribute(PLAIN_SVG, "");
        } else {
            let _ = chevron.remove_attribute(PLAIN_SVG);
        }
    }
}

impl Drop for GlyphState {
    fn drop(&mut self) {
        if !self.is_owner() {
            return;
        }
        if let Some(marked) = self.marked.get_mut().take() {
            let _ = marked.remove_attribute(PLAIN_SVG);
        }
        let _ = Reflect::delete_property(self.trigger.as_ref(), &OWNER.into());
    }
}

impl GlyphLease {
    pub(super) fn new(trigger: &Element) -> Option<Self> {
        let view = trigger.owner_document()?.default_view()?;
        let state = Rc::new(GlyphState {
            trigger: trigger.clone(),
            token: Object::new(),
            marked: RefCell::default(),
        });
        Reflect::set(trigger.as_ref(), &OWNER.into(), state.token.as_ref()).ok()?;
        state.update();
        let current = Rc::downgrade(&state);
        let callback = Closure::<dyn Fn()>::own_aborting(move || {
            if let Some(state) = current.upgrade() {
                state.update();
            }
        });
        let constructor = Reflect::get(view.as_ref(), &"MutationObserver".into())
            .ok()?
            .dyn_into::<Function>()
            .ok()?;
        let observer: GlyphObserver =
            Reflect::construct(&constructor, &Array::of1(callback.as_ref()))
                .ok()?
                .unchecked_into();
        let options = Object::new();
        for name in ["childList", "subtree", "characterData", "attributes"] {
            Reflect::set(&options, &name.into(), &JsValue::TRUE).ok()?;
        }
        Reflect::set(
            &options,
            &"attributeFilter".into(),
            &Array::of2(&"class".into(), &"style".into()),
        )
        .ok()?;
        observer.observe(trigger, &options).ok()?;
        Some(Self {
            _state: state,
            observer,
            _callback: callback,
        })
    }
}

impl Drop for GlyphLease {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}
