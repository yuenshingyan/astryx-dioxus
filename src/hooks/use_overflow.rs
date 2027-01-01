use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(any(target_arch = "wasm32", test))]
mod list_fit;
#[cfg(target_arch = "wasm32")]
mod list_observer;
pub(crate) mod standalone;

type OverflowMeasurement = (usize, usize);

pub(crate) fn use_overflow(
    id: String,
) -> (
    ReadSignal<Option<OverflowMeasurement>>,
    EventHandler<MountedEvent>,
) {
    #[cfg(target_arch = "wasm32")]
    return list_observer::use_controller(id);

    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = id;
        (
            use_signal(|| None::<OverflowMeasurement>).into(),
            use_callback(|_| ()),
        )
    }
}
