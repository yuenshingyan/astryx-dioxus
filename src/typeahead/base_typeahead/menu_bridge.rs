use dioxus::prelude::*;

#[derive(Clone, Copy)]
pub(in crate::typeahead) enum MenuCommand {
    Capture,
    Dialog,
    Restore,
    Primary,
    Select,
    Scroll,
}

type Mount = (MountedEvent, EventHandler<()>, EventHandler<()>);

#[derive(Clone, Copy)]
pub(in crate::typeahead) struct MenuBridge {
    #[cfg(target_arch = "wasm32")]
    controller: CopyValue<Option<browser::Controller>>,
}

impl MenuBridge {
    pub(in crate::typeahead) fn call(self, command: MenuCommand) {
        #[cfg(target_arch = "wasm32")]
        browser::command(self.controller, command);
        #[cfg(not(target_arch = "wasm32"))]
        let _ = command;
    }
}

pub(in crate::typeahead) fn use_menu_bridge() -> (MenuBridge, EventHandler<Mount>) {
    #[cfg(target_arch = "wasm32")]
    {
        let (controller, mount) = browser::use_menu_bridge();
        (MenuBridge { controller }, mount)
    }
    #[cfg(not(target_arch = "wasm32"))]
    (MenuBridge {}, use_callback(|_: Mount| {}))
}

#[cfg(target_arch = "wasm32")]
mod browser;
