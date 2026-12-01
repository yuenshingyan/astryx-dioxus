use dioxus::prelude::*;

use astryx_dioxus::{
    Card, CarouselProps, CarouselSlide, CarouselWithSnapPaging, SizeValue, SnapPages,
    SnapPagingOptions, SpacingStep, Stack, StackDirection, Switch, Text, TextColor, TextWeight,
    use_snap_paging,
};

#[component]
pub(super) fn UseSnapPagingExamples() -> Element {
    let mut is_one_card = use_signal(|| false);
    let paging = use_snap_paging(SnapPagingOptions {
        pages: if is_one_card() {
            SnapPages::Item
        } else {
            SnapPages::View
        },
    });
    let slides = [
        ("Welcome", "Swipe to see what is new."),
        ("Shared albums", "Invite friends to add their photos."),
        ("Memories", "See a day from years ago."),
        ("Search", "Find a photo by what is in it."),
        ("All set", "Your library is ready."),
    ]
    .into_iter()
    .map(|(title, body)| CarouselSlide {
        key: title.to_owned(),
        content: rsx! {
            Card { width: SizeValue::from(220), min_height: SizeValue::from(160),
                Stack { direction: StackDirection::Vertical, gap: SpacingStep::One,
                    Text { weight: TextWeight::Bold, "{title}" }
                    Text { color: TextColor::SECONDARY, "{body}" }
                }
            }
        },
    })
    .collect();

    rsx! {
        h3 { "useSnapPaging — Onboarding Pages" }
        Stack { direction: StackDirection::Vertical, gap: SpacingStep::Three,
            padding: SpacingStep::Two, max_width: SizeValue::from(520),
            Switch {
                label: "One card per flick",
                value: is_one_card(),
                on_change: move |value| is_one_card.set(value),
            }
            CarouselWithSnapPaging {
                has_snap: paging,
                carousel: CarouselProps {
                    label: "Onboarding".to_owned(),
                    slides,
                    gap: SpacingStep::Two,
                    padding: None,
                    has_snap: false,
                    has_buttons: true,
                    has_edge_fade: true,
                    previous_label: "Previous slides".to_owned(),
                    next_label: "Next slides".to_owned(),
                    slide_label: None,
                    class: String::new(),
                },
            }
        }
    }
}
