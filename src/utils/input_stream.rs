// Platform bridge for the utils-owned shared input channel.
pub(crate) const INPUT_STREAM_CONTROLLER: &str = concat!(
    include_str!("shared_realm.js"),
    "\n",
    include_str!("node_type.js"),
    "\n",
    include_str!("input_stream.js"),
);
