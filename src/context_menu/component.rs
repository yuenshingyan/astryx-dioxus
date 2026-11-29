use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use crate::dropdown_menu::SubMenuRegions;
use crate::{NavHeadingMenu, use_size};

/// Desktop context menu for a focusable region and caller-composed menu rows.
/// Action rows inherit the surrounding `SizeProvider`, or medium by default.
#[component]
pub fn ContextMenu(
    label: String,
    children: Element,
    menu_content: Element,
    #[props(default)] is_disabled: bool,
    #[props(default)] on_open_change: Option<EventHandler<bool>>,
) -> Element {
    let id = use_hook(|| format!("astryx-context-menu-{}", current_scope_id().0));
    let mount_id = id.clone();
    let size = use_size(None).as_str();
    let mut controller = use_signal(|| None::<document::Eval>);
    let notify = use_callback(move |open| {
        if let Some(handler) = on_open_change {
            handler.call(open);
        }
    });
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    let rows = rsx! {
        NavHeadingMenu { id: id.clone(), class: "astryx-context-menu", popover: "auto", tabindex: -1,
            "aria-label": label, "data-menu-row-size": size,
            onmounted: move |_: MountedEvent| {
                if let Some(eval) = *controller.peek() { let _ = eval.send(()); }
                let mut eval = document::eval(concat!(
                    include_str!("../dropdown_menu/menu_item_roles.js"),
                    include_str!("../dropdown_menu/dropdown_submenus.js"),
                    include_str!("context_menu.js"),
                ));
                let _ = eval.send(mount_id.clone());
                controller.set(Some(eval));
                spawn(async move {
                    while let Ok(open) = eval.recv::<bool>().await { notify.call(open); }
                });
            },
            {menu_content}
        }
    };
    rsx! {
        div { id: "{id}-trigger", tabindex: 0, "data-context-menu-disabled": is_disabled.to_string(), {children} }
        ContextMenuRows { content: rows }
    }
}

#[component]
fn ContextMenuRows(content: Element) -> Element {
    use_context_provider(|| SubMenuRegions::Suppressed);
    content
}
