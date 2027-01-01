// Adapted from Astryx Layer/layerHost.ts, pin 476a3153417dbf75c565f7df05b0784e94ddd59e.
use web_sys::Element;

use crate::private_attributes::layer_portal_boundary::is_renderer_managed_root;
use crate::private_attributes::layer_root::is_layer_root;

pub(crate) fn resolve_layer_portal_target(inline_parent: Option<Element>) -> Option<Element> {
    let mut outermost_unsafe = None;
    let mut is_target_layer_owned = false;
    for node in std::iter::successors(inline_parent, |node| node.parent_element()) {
        let tag = node.local_name().to_ascii_lowercase();
        if tag == "dialog" {
            break;
        }
        if is_layer_root(&node) {
            is_target_layer_owned = true;
        }
        if is_unsafe_host(&tag) {
            outermost_unsafe = Some(node);
            is_target_layer_owned = false;
        } else if outermost_unsafe.is_some()
            && !is_target_layer_owned
            && is_renderer_managed_root(&node)
        {
            outermost_unsafe = Some(node);
        }
    }
    outermost_unsafe?.parent_element()
}

fn is_unsafe_host(tag: &str) -> bool {
    matches!(
        tag,
        "p" | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "dt"
            | "pre"
            | "legend"
            | "data"
            | "dfn"
            | "meter"
            | "output"
            | "progress"
            | "option"
            | "optgroup"
            | "table"
            | "thead"
            | "tbody"
            | "tfoot"
            | "tr"
            | "colgroup"
            | "ul"
            | "ol"
            | "menu"
            | "dl"
            | "select"
            | "datalist"
            | "picture"
            | "hgroup"
            | "ruby"
            | "rt"
            | "rp"
            | "a"
            | "button"
            | "label"
            | "summary"
            | "span"
            | "em"
            | "strong"
            | "b"
            | "i"
            | "u"
            | "s"
            | "small"
            | "mark"
            | "code"
            | "kbd"
            | "samp"
            | "var"
            | "sub"
            | "sup"
            | "abbr"
            | "cite"
            | "q"
            | "time"
            | "bdi"
            | "bdo"
            | "ins"
            | "del"
    )
}
