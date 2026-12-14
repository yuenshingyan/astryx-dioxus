// Layer owns entrance holds. Shared input/DOM utilities retain their own files.
// Consumers prepend INPUT_STREAM_CONTROLLER once before this bridge.
pub(crate) const ENTRANCE_INPUT_CONTROLLER: &str = concat!(
    include_str!("../utils/touch_queries.js"),
    "\n",
    include_str!("../utils/coarse_pointer.js"),
    "\n",
    include_str!("../utils/flat_tree.js"),
    "\n",
    include_str!("input_hold.js"),
    "\n",
    include_str!("hold_entrance_input.js"),
);
