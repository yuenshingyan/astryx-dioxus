//! Real region/handle release motion without unrelated showcase timers.
use astryx_dioxus::{
    ResizableOptions, ResizeDirection, ResizeHandleWithOptions, STYLES, UseResizableSingleConfig,
    pixel, use_resizable_single,
};
use dioxus::prelude::*;

fn main() {
    dioxus::launch(App);
}

#[derive(Clone, Copy, Default, PartialEq)]
enum PaneSizing {
    #[default]
    Physical,
    Logical,
}

#[component]
fn App() -> Element {
    rsx! {
        document::Style { "{STYLES}" }
        document::Style { "body {{margin:24px;font-family:system-ui;}} .release-row {{display:flex;position:relative;width:700px;height:180px;overflow:visible;}} .release-pane {{flex:none;min-width:0;min-height:0;box-sizing:border-box;overflow:auto;background:#c8dded;}} .release-neighbour {{flex:1;min-width:0;min-height:0;background:#f3d9af;}} section {{margin-bottom:32px;}}" }
        main {
            PaneCase { identity:"ltr", direction:ResizeDirection::Horizontal }
            PaneCase { identity:"rtl", direction:ResizeDirection::Horizontal, is_rtl:true }
            PaneCase { identity:"reversed", direction:ResizeDirection::Horizontal, is_reversed:true }
            PaneCase { identity:"vertical", direction:ResizeDirection::Vertical }
            PaneCase { identity:"vertical-reversed", direction:ResizeDirection::Vertical, is_reversed:true }
            PaneCase { identity:"divider", direction:ResizeDirection::Horizontal, has_divider:true }
            PaneCase { identity:"logical", direction:ResizeDirection::Horizontal, sizing:PaneSizing::Logical }
        }
    }
}

#[component]
fn PaneCase(
    identity: String,
    direction: ResizeDirection,
    #[props(default)] is_rtl: bool,
    #[props(default)] is_reversed: bool,
    #[props(default)] has_divider: bool,
    #[props(default)] sizing: PaneSizing,
) -> Element {
    let mut events = use_signal(Vec::<String>::new);
    let mut is_disabled = use_signal(|| false);
    let mut is_handle_shown = use_signal(|| true);
    let mut is_mirroring_changed = use_signal(|| false);
    let mut pane_generation = use_signal(|| 0_u64);
    let options = ResizableOptions {
        default_size: pixel(320.0),
        min_size: pixel(80.0),
        max_size: Some(pixel(520.0)),
        basis_id: Some(format!("{identity}-row")),
        direction,
        collapsible: true,
        collapse_threshold: 40.0,
        snaps: vec![160.0, 320.0, 480.0],
    };
    let config = UseResizableSingleConfig::new(options)
        .with_auto_save_id(format!("release-{identity}"))
        .with_on_size_change(EventHandler::new(move |size| {
            events.write().push(format!("size:{size}"))
        }))
        .with_on_collapse_change(EventHandler::new(move |is_collapsed| {
            events.write().push(format!("collapse:{is_collapsed}"))
        }));
    let region = use_resizable_single(config);
    let pane_id = format!("{identity}-pane");
    let is_vertical = direction == ResizeDirection::Vertical;
    let pane_style = match (sizing, is_vertical) {
        (PaneSizing::Physical, true) => format!("height:{}px;width:180px", region.size()),
        (PaneSizing::Physical, false) => format!("width:{}px;height:180px", region.size()),
        (PaneSizing::Logical, true) => format!("block-size:{}px;inline-size:180px", region.size()),
        (PaneSizing::Logical, false) => format!("inline-size:{}px;block-size:180px", region.size()),
    };
    let mirroring = is_rtl ^ is_mirroring_changed();
    let generation = pane_generation();
    let event_text = events.read().join("|");
    rsx! {
        section { id:"{identity}-case",
            h2 { "{identity} release" }
            button { id:"{identity}-disable", onclick:move |_|is_disabled.toggle(), "Toggle disabled" }
            button { id:"{identity}-mount", onclick:move |_|is_handle_shown.toggle(), "Mount/remove handle" }
            button { id:"{identity}-reset", onclick:move |_|region.resize(320.0), "Reset" }
            button { id:"{identity}-mirror", onclick:move |_|is_mirroring_changed.toggle(), "Toggle axis mirroring" }
            button { id:"{identity}-replace", onclick:move |_|pane_generation+=1, "Replace pane" }
            output { id:"{identity}-value", "{region.size()}" }
            output { id:"{identity}-collapsed", "{region.is_collapsed()}" }
            output { id:"{identity}-events", "{event_text}" }
            div { id:"{identity}-row",class:"release-row",dir:if is_rtl{"rtl"}else{"ltr"},
                style:if is_vertical{"flex-direction:column;width:180px;height:700px"}else{""},
                if is_reversed {
                    div { id:"{identity}-neighbour",class:"release-neighbour", "Content beside the pane" }
                }
                if is_reversed && is_handle_shown() {
                    ResizeHandleWithOptions { controls:pane_id.clone(),resizable:region,direction,is_reversed,is_rtl:mirroring,has_divider,is_disabled:is_disabled(),label:format!("{identity} release handle") }
                }
                for current_generation in [generation] {
                    div { key:"{current_generation}",id:pane_id.clone(),class:"release-pane",style:pane_style.clone(),
                        p { "Resizable content, retained while its edge conceals." }
                        button { "Pane action" }
                    }
                }
                if !is_reversed && is_handle_shown() {
                    ResizeHandleWithOptions { controls:pane_id.clone(),resizable:region,direction,is_reversed,is_rtl:mirroring,has_divider,is_disabled:is_disabled(),label:format!("{identity} release handle") }
                }
                if !is_reversed {
                    div { id:"{identity}-neighbour",class:"release-neighbour", "Content beside the pane" }
                }
            }
        }
    }
}
