use super::component::InputStatusType;

#[cfg(target_arch = "wasm32")]
mod browser;

pub(super) fn use_field_status_announcement(id: String, message: String, status: InputStatusType) {
    #[cfg(target_arch = "wasm32")]
    browser::use_status_announcement(id, message, status == InputStatusType::Error);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (id, message, status);
}
