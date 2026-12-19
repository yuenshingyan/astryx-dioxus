// Keep the resolver and the independently owned attribute protocols in their
// original modules. Eval consumers receive one scoped source prelude.
pub(crate) const LAYER_HOST_CONTROLLER: &str = concat!(
    include_str!("../private_attributes/layer_root.js"),
    "\n",
    include_str!("../private_attributes/layer_portal_boundary.js"),
    "\n",
    include_str!("layer_host.js"),
);
