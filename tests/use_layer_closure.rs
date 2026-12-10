use astryx_dioxus::LayerPlacement;

#[test]
fn shared_placement_defaults_to_source_above_not_popover_below() {
    // Popover has a separate Below default; do not let that change the shared
    // source default used by context-layer consumers.
    assert_eq!(LayerPlacement::default(), LayerPlacement::Above);
    assert_eq!(LayerPlacement::default().as_str(), "above");
}
