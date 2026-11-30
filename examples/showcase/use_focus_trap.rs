use dioxus::prelude::*;

use astryx_dioxus::{
    Button, ButtonVariant, Card, HStack, SizeValue, SpacingStep, StackCrossAlignment,
    StackMainAlignment, Text, TextInput, TextWeight, UseFocusTrapOptions, VStack, use_focus_trap,
};

#[component]
pub(super) fn UseFocusTrapExamples() -> Element {
    let mut is_open = use_signal(|| false);
    let mut title = use_signal(|| String::from("Update onboarding guide"));
    let mut draft = use_signal(String::new);
    let close = use_callback(move |()| is_open.set(false));
    let trap = use_focus_trap(UseFocusTrapOptions {
        is_active: is_open(),
        on_escape: Some(close),
    });

    rsx! {
        section { id: "use-focus-trap-examples",
            h2 { "useFocusTrap — Quick Edit Panel" }
            HStack { gap: SpacingStep::Four, v_align: StackCrossAlignment::Start,
                VStack { gap: SpacingStep::Two,
                    Text { id: "focus-trap-title", weight: TextWeight::Bold, "{title}" }
                    Button { id: "focus-trap-trigger", label: "Quick edit", aria_haspopup: "dialog",
                        onclick: move |_| {
                            draft.set(title.peek().clone());
                            is_open.set(true);
                        },
                    }
                }
                if is_open() {
                    Card {
                        id: "focus-trap-panel", role: "dialog", aria_label: "Quick edit",
                        width: SizeValue::from(280), padding: SpacingStep::Four,
                        onmounted: move |event: MountedEvent| {
                            trap.container_ref.call(event);
                            trap.focus_first();
                        },
                        VStack { gap: SpacingStep::Three,
                            TextInput { id: "focus-trap-input", label: "Title", value: draft(),
                                on_change: move |value| draft.set(value),
                            }
                            HStack { gap: SpacingStep::Two, h_align: StackMainAlignment::End,
                                Button { id: "focus-trap-cancel", label: "Cancel",
                                    variant: ButtonVariant::Secondary, onclick: move |_| close.call(()),
                                }
                                Button { id: "focus-trap-save", label: "Save",
                                    variant: ButtonVariant::Primary,
                                    onclick: move |_| {
                                        title.set(draft.peek().clone());
                                        close.call(());
                                    },
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
