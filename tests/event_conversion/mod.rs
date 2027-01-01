use std::any::Any;

use dioxus::html::geometry::{ClientPoint, ElementPoint, PagePoint, ScreenPoint};
use dioxus::html::input_data::{MouseButton, MouseButtonSet};
use dioxus::html::{
    self as html, Code, FileData, FormData, FormValue, HasFileData, HasFormData, HasKeyboardData,
    HasMouseData, HtmlEventConverter, InteractionElementOffset, InteractionLocation, Key,
    KeyboardData, Location, Modifiers, ModifiersInteraction, MouseData, PlatformEventData,
    PointerInteraction,
};

// SSR has no renderer to install an event converter. Provide only the native
// payloads these tests dispatch and let Dioxus own propagation and cancellation.
pub(super) struct TestEventConverter;

macro_rules! unsupported_events {
    ($($method:ident => $data:ident),* $(,)?) => {
        $(fn $method(&self, _: &PlatformEventData) -> html::$data {
            panic!("unexpected event conversion: {}", stringify!($method));
        })*
    };
}

impl HtmlEventConverter for TestEventConverter {
    fn convert_mouse_data(&self, event: &PlatformEventData) -> MouseData {
        event
            .downcast::<TestMouseData>()
            .expect("test mouse payload")
            .clone()
            .into()
    }

    fn convert_form_data(&self, event: &PlatformEventData) -> FormData {
        event
            .downcast::<TestFormData>()
            .expect("test form payload")
            .clone()
            .into()
    }

    fn convert_keyboard_data(&self, event: &PlatformEventData) -> KeyboardData {
        event
            .downcast::<TestKeyboardData>()
            .expect("test keyboard payload")
            .clone()
            .into()
    }

    unsupported_events! {
        convert_animation_data => AnimationData,
        convert_cancel_data => CancelData,
        convert_clipboard_data => ClipboardData,
        convert_composition_data => CompositionData,
        convert_drag_data => DragData,
        convert_focus_data => FocusData,
        convert_image_data => ImageData,
        convert_media_data => MediaData,
        convert_mounted_data => MountedData,
        convert_pointer_data => PointerData,
        convert_resize_data => ResizeData,
        convert_scroll_data => ScrollData,
        convert_selection_data => SelectionData,
        convert_toggle_data => ToggleData,
        convert_touch_data => TouchData,
        convert_transition_data => TransitionData,
        convert_visible_data => VisibleData,
        convert_wheel_data => WheelData,
    }
}

#[derive(Clone)]
pub(super) struct TestMouseData;

impl HasMouseData for TestMouseData {
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl InteractionLocation for TestMouseData {
    fn client_coordinates(&self) -> ClientPoint {
        ClientPoint::default()
    }

    fn page_coordinates(&self) -> PagePoint {
        PagePoint::default()
    }

    fn screen_coordinates(&self) -> ScreenPoint {
        ScreenPoint::default()
    }
}

impl InteractionElementOffset for TestMouseData {
    fn element_coordinates(&self) -> ElementPoint {
        ElementPoint::default()
    }
}

impl ModifiersInteraction for TestMouseData {
    fn modifiers(&self) -> Modifiers {
        Modifiers::empty()
    }
}

impl PointerInteraction for TestMouseData {
    fn held_buttons(&self) -> MouseButtonSet {
        MouseButtonSet::empty()
    }

    fn trigger_button(&self) -> Option<MouseButton> {
        Some(MouseButton::Primary)
    }
}

#[derive(Clone)]
pub(super) struct TestFormData {
    pub(super) value: String,
}

impl HasFileData for TestFormData {
    fn files(&self) -> Vec<FileData> {
        Vec::new()
    }
}

impl HasFormData for TestFormData {
    fn value(&self) -> String {
        self.value.clone()
    }

    fn valid(&self) -> bool {
        true
    }

    fn values(&self) -> Vec<(String, FormValue)> {
        Vec::new()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[derive(Clone)]
pub(super) struct TestKeyboardData {
    pub(super) key: Key,
    pub(super) code: Code,
    pub(super) location: Location,
    pub(super) is_auto_repeating: bool,
    pub(super) modifiers: Modifiers,
    pub(super) is_composing: bool,
}

impl ModifiersInteraction for TestKeyboardData {
    fn modifiers(&self) -> Modifiers {
        self.modifiers
    }
}

impl HasKeyboardData for TestKeyboardData {
    fn key(&self) -> Key {
        self.key.clone()
    }

    fn code(&self) -> Code {
        self.code
    }

    fn location(&self) -> Location {
        self.location
    }

    fn is_auto_repeating(&self) -> bool {
        self.is_auto_repeating
    }

    fn is_composing(&self) -> bool {
        self.is_composing
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
