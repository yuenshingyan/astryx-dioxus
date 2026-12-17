use std::future::Future;
use std::pin::Pin;

use astryx_dioxus::{
    Button, ButtonElevation, ButtonSize, ButtonType, ButtonVariant, DropdownMenu,
    DropdownMenuDivider, DropdownMenuItem, DropdownMenuItemVariant, STYLES,
};
use dioxus::prelude::*;

#[path = "../src/toast/pattern.rs"]
mod toast_pattern;

#[path = "showcase/alert_dialog.rs"]
mod alert_dialog;
#[path = "showcase/app_shell.rs"]
mod app_shell;
#[path = "showcase/aspect_ratio.rs"]
mod aspect_ratio;
#[path = "showcase/avatar.rs"]
mod avatar;
#[path = "showcase/avatar_group.rs"]
mod avatar_group;
#[path = "showcase/avatar_group_overflow.rs"]
mod avatar_group_overflow;
#[path = "showcase/avatar_status_dot.rs"]
mod avatar_status_dot;
#[path = "showcase/badge.rs"]
mod badge;
#[path = "showcase/banner.rs"]
mod banner;
#[path = "showcase/base_typeahead.rs"]
mod base_typeahead;
#[path = "showcase/blockquote.rs"]
mod blockquote;
#[path = "showcase/bottom_sheet.rs"]
mod bottom_sheet;
#[path = "showcase/bottom_sheet_switcher.rs"]
mod bottom_sheet_switcher;
#[path = "showcase/breadcrumb_item.rs"]
mod breadcrumb_item;
#[path = "showcase/breadcrumbs.rs"]
mod breadcrumbs;
#[path = "showcase/button_contract.rs"]
mod button_contract;
#[path = "showcase/button_group.rs"]
mod button_group;
#[path = "showcase/button_patterns.rs"]
mod button_patterns;
#[path = "showcase/calendar.rs"]
mod calendar;
#[path = "showcase/card.rs"]
mod card;
#[path = "showcase/carousel.rs"]
mod carousel;
#[path = "showcase/center.rs"]
mod center;
#[path = "showcase/chat_composer.rs"]
mod chat_composer;
#[path = "showcase/chat_composer_drawer.rs"]
mod chat_composer_drawer;
#[path = "showcase/chat_composer_input.rs"]
mod chat_composer_input;
#[path = "showcase/chat_composer_token_element.rs"]
mod chat_composer_token_element;
#[path = "showcase/chat_dictation_button.rs"]
mod chat_dictation_button;
#[path = "showcase/chat_layout.rs"]
mod chat_layout;
#[path = "showcase/chat_layout_scroll_button.rs"]
mod chat_layout_scroll_button;
#[path = "showcase/chat_message.rs"]
mod chat_message;
#[path = "showcase/chat_message_bubble.rs"]
mod chat_message_bubble;
#[path = "showcase/chat_message_list.rs"]
mod chat_message_list;
#[path = "showcase/chat_message_metadata.rs"]
mod chat_message_metadata;
#[path = "showcase/chat_send_button.rs"]
mod chat_send_button;
#[path = "showcase/chat_system_message.rs"]
mod chat_system_message;
#[path = "showcase/chat_tokenized_text.rs"]
mod chat_tokenized_text;
#[path = "showcase/chat_tool_calls.rs"]
mod chat_tool_calls;
#[path = "showcase/check_indicator.rs"]
mod check_indicator;
#[path = "showcase/checkbox_indicator.rs"]
mod checkbox_indicator;
#[path = "showcase/checkbox_input.rs"]
mod checkbox_input;
#[path = "showcase/checkbox_list.rs"]
mod checkbox_list;
#[path = "showcase/checkbox_list_item.rs"]
mod checkbox_list_item;
#[path = "showcase/citation.rs"]
mod citation;
#[path = "showcase/clickable_card.rs"]
mod clickable_card;
#[path = "showcase/code_block.rs"]
mod code_block;
#[path = "showcase/collapsible.rs"]
mod collapsible;
#[path = "showcase/collapsible_group.rs"]
mod collapsible_group;
#[path = "showcase/command_palette.rs"]
mod command_palette;
#[path = "showcase/command_palette_empty.rs"]
mod command_palette_empty;
#[path = "showcase/command_palette_footer.rs"]
mod command_palette_footer;
#[path = "showcase/command_palette_group.rs"]
mod command_palette_group;
#[path = "showcase/command_palette_input.rs"]
mod command_palette_input;
#[path = "showcase/command_palette_item.rs"]
mod command_palette_item;
#[path = "showcase/command_palette_list.rs"]
mod command_palette_list;
#[path = "showcase/complex_selector.rs"]
mod complex_selector;
#[path = "showcase/context_menu.rs"]
mod context_menu;
#[path = "showcase/context_menu_group.rs"]
mod context_menu_group;
#[path = "showcase/context_menu_item.rs"]
mod context_menu_item;
#[path = "showcase/date_input.rs"]
mod date_input;
#[path = "showcase/date_range_input.rs"]
mod date_range_input;
#[path = "showcase/date_time_input.rs"]
mod date_time_input;
#[path = "showcase/dialog.rs"]
mod dialog;
#[path = "showcase/dialog_header.rs"]
mod dialog_header;
#[path = "showcase/divider.rs"]
mod divider;
#[path = "showcase/drawer.rs"]
mod drawer;
#[path = "showcase/drawer_header.rs"]
mod drawer_header;
#[path = "showcase/dropdown_menu.rs"]
mod dropdown_menu;
#[path = "showcase/dropdown_menu_checkbox_item.rs"]
mod dropdown_menu_checkbox_item;
#[path = "showcase/dropdown_menu_group.rs"]
mod dropdown_menu_group;
#[path = "showcase/dropdown_menu_item.rs"]
mod dropdown_menu_item;
#[path = "showcase/dropdown_menu_radio_group.rs"]
mod dropdown_menu_radio_group;
#[path = "showcase/dropdown_menu_sub_menu.rs"]
mod dropdown_menu_sub_menu;
#[path = "showcase/dropdown_sub_menu.rs"]
mod dropdown_sub_menu;
#[path = "showcase/empty_state.rs"]
mod empty_state;
#[path = "showcase/field.rs"]
mod field;
#[path = "showcase/field_label.rs"]
mod field_label;
#[path = "showcase/field_status.rs"]
mod field_status;
#[path = "showcase/file_input.rs"]
mod file_input;
#[path = "showcase/form_layout.rs"]
mod form_layout;
#[path = "showcase/grid.rs"]
mod grid;
#[path = "showcase/grid_span.rs"]
mod grid_span;
#[path = "showcase/h_stack.rs"]
mod h_stack;
#[path = "showcase/heading.rs"]
mod heading;
#[path = "showcase/hover_card.rs"]
mod hover_card;
#[path = "showcase/icon.rs"]
mod icon;
#[path = "showcase/icon_button.rs"]
mod icon_button;
#[path = "showcase/info_tip.rs"]
mod info_tip;
#[path = "showcase/input_group.rs"]
mod input_group;
#[path = "showcase/input_group_text.rs"]
mod input_group_text;
#[path = "showcase/internationalization_provider.rs"]
mod internationalization_provider;
#[path = "showcase/item.rs"]
mod item;
#[path = "showcase/kbd.rs"]
mod kbd;
#[path = "showcase/layer_membership_contexts.rs"]
mod layer_membership_contexts;
#[path = "showcase/layer_provider.rs"]
mod layer_provider;
#[path = "showcase/layer_scoped_context.rs"]
mod layer_scoped_context;
#[path = "showcase/layer_shared_contexts.rs"]
mod layer_shared_contexts;
#[path = "showcase/layout.rs"]
mod layout;
#[path = "showcase/layout_content.rs"]
mod layout_content;
#[path = "showcase/layout_footer.rs"]
mod layout_footer;
#[path = "showcase/layout_header.rs"]
mod layout_header;
#[path = "showcase/layout_panel.rs"]
mod layout_panel;
#[path = "showcase/lightbox.rs"]
mod lightbox;
#[path = "showcase/link.rs"]
mod link;
#[path = "showcase/link_provider.rs"]
mod link_provider;
#[path = "showcase/list.rs"]
mod list;
#[path = "showcase/list_item.rs"]
mod list_item;
#[path = "showcase/media_theme.rs"]
mod media_theme;
#[path = "showcase/metadata_list.rs"]
mod metadata_list;
#[path = "showcase/metadata_list_item.rs"]
mod metadata_list_item;
#[path = "showcase/mobile_nav.rs"]
mod mobile_nav;
#[path = "showcase/mobile_nav_toggle.rs"]
mod mobile_nav_toggle;
#[path = "showcase/more_menu.rs"]
mod more_menu;
#[path = "showcase/multi_selector.rs"]
mod multi_selector;
#[path = "showcase/nav_heading_menu.rs"]
mod nav_heading_menu;
#[path = "showcase/nav_heading_menu_item.rs"]
mod nav_heading_menu_item;
#[path = "showcase/nav_icon.rs"]
mod nav_icon;
#[path = "showcase/number_input.rs"]
mod number_input;
#[path = "showcase/outline.rs"]
mod outline;
#[path = "showcase/overflow_list.rs"]
mod overflow_list;
#[path = "showcase/overlay.rs"]
mod overlay;
#[path = "showcase/pagination.rs"]
mod pagination;
#[path = "showcase/popover.rs"]
mod popover;
#[path = "showcase/power_search.rs"]
mod power_search;
#[path = "showcase/progress_bar.rs"]
mod progress_bar;
#[path = "showcase/radio_indicator.rs"]
mod radio_indicator;
#[path = "showcase/radio_list.rs"]
mod radio_list;
#[path = "showcase/resize_handle.rs"]
mod resize_handle;
#[path = "showcase/scrollable_area.rs"]
mod scrollable_area;
#[path = "showcase/section.rs"]
mod section;
#[path = "showcase/segmented_control.rs"]
mod segmented_control;
#[path = "showcase/segmented_control_item.rs"]
mod segmented_control_item;
#[path = "showcase/selectable_card.rs"]
mod selectable_card;
#[path = "showcase/selector.rs"]
mod selector;
#[path = "showcase/selector_option.rs"]
mod selector_option;
#[path = "showcase/side_nav.rs"]
mod side_nav;
#[path = "showcase/side_nav_collapse_button.rs"]
mod side_nav_collapse_button;
#[path = "showcase/side_nav_heading.rs"]
mod side_nav_heading;
#[path = "showcase/side_nav_item.rs"]
mod side_nav_item;
#[path = "showcase/side_nav_section.rs"]
mod side_nav_section;
#[path = "showcase/size_context.rs"]
mod size_context;
#[path = "showcase/skeleton.rs"]
mod skeleton;
#[path = "showcase/slider.rs"]
mod slider;
#[path = "showcase/spinner.rs"]
mod spinner;
#[path = "showcase/stack.rs"]
mod stack;
#[path = "showcase/stack_item.rs"]
mod stack_item;
#[path = "showcase/status_dot.rs"]
mod status_dot;
#[path = "showcase/step.rs"]
mod step;
#[path = "showcase/stepper.rs"]
mod stepper;
#[path = "showcase/switch.rs"]
mod switch;
#[path = "showcase/syntax_theme.rs"]
mod syntax_theme;
#[path = "showcase/tab.rs"]
mod tab;
#[path = "showcase/tab_list.rs"]
mod tab_list;
#[path = "showcase/tab_menu.rs"]
mod tab_menu;
#[path = "showcase/table.rs"]
mod table;
#[path = "showcase/table_header.rs"]
mod table_header;
#[path = "showcase/table_selection_toolbar.rs"]
mod table_selection_toolbar;
#[path = "showcase/text.rs"]
mod text;
#[path = "showcase/text_area.rs"]
mod text_area;
#[path = "showcase/text_input.rs"]
mod text_input;
#[path = "showcase/theme.rs"]
mod theme;
#[path = "showcase/thumbnail.rs"]
mod thumbnail;
#[path = "showcase/time_input.rs"]
mod time_input;
#[path = "showcase/timer.rs"]
mod timer;
#[path = "showcase/timestamp.rs"]
mod timestamp;
#[path = "showcase/toast.rs"]
mod toast;
#[path = "showcase/toggle_button.rs"]
mod toggle_button;
#[path = "showcase/toggle_button_group.rs"]
mod toggle_button_group;
#[path = "showcase/token.rs"]
mod token;
#[path = "showcase/tokenizer.rs"]
mod tokenizer;
#[path = "showcase/toolbar.rs"]
mod toolbar;
#[path = "showcase/tooltip.rs"]
mod tooltip;
#[path = "showcase/top_nav.rs"]
mod top_nav;
#[path = "showcase/top_nav_featured_card.rs"]
mod top_nav_featured_card;
#[path = "showcase/top_nav_heading.rs"]
mod top_nav_heading;
#[path = "showcase/top_nav_item.rs"]
mod top_nav_item;
#[path = "showcase/top_nav_mega_menu.rs"]
mod top_nav_mega_menu;
#[path = "showcase/top_nav_mega_menu_item.rs"]
mod top_nav_mega_menu_item;
#[path = "showcase/top_nav_menu.rs"]
mod top_nav_menu;
#[path = "showcase/tree_list.rs"]
mod tree_list;
#[path = "showcase/tree_list_catalog.rs"]
mod tree_list_catalog;
#[path = "showcase/typeahead.rs"]
mod typeahead;
#[path = "showcase/typeahead_item.rs"]
mod typeahead_item;
#[path = "showcase/typography_animation.rs"]
mod typography_animation;
#[path = "showcase/use_clickable_container.rs"]
mod use_clickable_container;
#[path = "showcase/use_collator.rs"]
mod use_collator;
#[path = "showcase/use_container_reveal.rs"]
mod use_container_reveal;
#[path = "showcase/use_grid_focus.rs"]
mod use_grid_focus;
#[path = "showcase/use_hotkeys.rs"]
mod use_hotkeys;
#[path = "showcase/use_image_mode.rs"]
mod use_image_mode;
#[path = "showcase/use_imperative_dialog.rs"]
mod use_imperative_dialog;
#[path = "showcase/use_indicator_focus_ring.rs"]
mod use_indicator_focus_ring;
#[path = "showcase/use_input_container.rs"]
mod use_input_container;
#[path = "showcase/use_input_status_icon.rs"]
mod use_input_status_icon;
#[path = "showcase/use_interactive_role.rs"]
mod use_interactive_role;
#[path = "showcase/use_media_query.rs"]
mod use_media_query;
#[path = "showcase/use_merged_refs.rs"]
mod use_merged_refs;
#[path = "showcase/use_overflow.rs"]
mod use_overflow;
#[path = "showcase/v_stack.rs"]
mod v_stack;
#[path = "showcase/visually_hidden.rs"]
mod visually_hidden;

use alert_dialog::AlertDialogExamples;
use app_shell::AppShellExamples;
use aspect_ratio::AspectRatioExamples;
use avatar::AvatarExamples;
use avatar_group::AvatarGroupExamples;
use avatar_group_overflow::AvatarGroupOverflowExamples;
use avatar_status_dot::AvatarStatusDotExamples;
use badge::BadgeExamples;
use banner::BannerExamples;
use base_typeahead::BaseTypeaheadExamples;
use blockquote::BlockquoteExamples;
use bottom_sheet::BottomSheetExamples;
use bottom_sheet_switcher::BottomSheetSwitcherExamples;
use breadcrumb_item::BreadcrumbItemExamples;
use breadcrumbs::BreadcrumbsExamples;
use button_contract::ButtonContractExamples;
use button_group::ButtonGroupExamples;
use button_patterns::DocumentedButtonPatterns;
use calendar::CalendarExamples;
use card::CardExamples;
use carousel::CarouselExamples;
use center::CenterExamples;
use chat_composer::ChatComposerExamples;
use chat_composer_drawer::ChatComposerDrawerExamples;
use chat_composer_input::ChatComposerInputExamples;
use chat_composer_token_element::ChatComposerTokenElementExamples;
use chat_dictation_button::ChatDictationButtonExamples;
use chat_layout::ChatLayoutExamples;
use chat_layout_scroll_button::ChatLayoutScrollButtonExamples;
use chat_message::ChatMessageExamples;
use chat_message_bubble::ChatMessageBubbleExamples;
use chat_message_list::ChatMessageListExamples;
use chat_message_metadata::ChatMessageMetadataExamples;
use chat_send_button::ChatSendButtonExamples;
use chat_system_message::ChatSystemMessageExamples;
use chat_tokenized_text::ChatTokenizedTextExamples;
use chat_tool_calls::ChatToolCallsExamples;
use check_indicator::CheckIndicatorExamples;
use checkbox_indicator::CheckboxIndicatorExamples;
use checkbox_input::CheckboxInputExamples;
use checkbox_list::CheckboxListExamples;
use checkbox_list_item::CheckboxListItemExamples;
use citation::CitationExamples;
use clickable_card::ClickableCardExamples;
use code_block::CodeBlockExamples;
use collapsible::CollapsibleExamples;
use collapsible_group::CollapsibleGroupExamples;
use command_palette::CommandPaletteExamples;
use command_palette_empty::CommandPaletteEmptyExamples;
use command_palette_footer::CommandPaletteFooterExamples;
use command_palette_group::CommandPaletteGroupExamples;
use command_palette_input::CommandPaletteInputExamples;
use command_palette_item::CommandPaletteItemExamples;
use command_palette_list::CommandPaletteListExamples;
use complex_selector::ComplexSelectorExamples;
use context_menu::ContextMenuExamples;
use context_menu_group::ContextMenuGroupExamples;
use context_menu_item::ContextMenuItemExamples;
use date_input::DateInputExamples;
use date_range_input::DateRangeInputExamples;
use date_time_input::DateTimeInputExamples;
use dialog::DialogExamples;
use dialog_header::DialogHeaderExamples;
use divider::DividerExamples;
use drawer::DrawerExamples;
use drawer_header::DrawerHeaderExamples;
use dropdown_menu::DropdownMenuExamples;
use dropdown_menu_checkbox_item::DropdownMenuCheckboxItemExamples;
use dropdown_menu_group::DropdownMenuGroupExamples;
use dropdown_menu_item::DropdownMenuItemExamples;
use dropdown_menu_radio_group::DropdownMenuRadioGroupExamples;
use dropdown_menu_sub_menu::DropdownSubMenuStates;
use dropdown_sub_menu::DropdownSubMenuExamples;
use empty_state::EmptyStateExamples;
use field::FieldExamples;
use field_label::FieldLabelExamples;
use field_status::FieldStatusExamples;
use file_input::FileInputExamples;
use form_layout::FormLayoutExamples;
use grid::GridExamples;
use grid_span::GridSpanExamples;
use h_stack::HStackExamples;
use heading::HeadingExamples;
use hover_card::HoverCardExamples;
use icon::IconExamples;
use icon_button::IconButtonExamples;
use info_tip::InfoTipExamples;
use input_group::InputGroupExamples;
use input_group_text::InputGroupTextExamples;
use internationalization_provider::InternationalizationProviderExamples;
use item::ItemExamples;
use kbd::KbdExamples;
use layer_membership_contexts::LayerMembershipContextExamples;
use layer_provider::LayerProviderExamples;
use layer_scoped_context::LayerDefaultContextExamples;
use layer_shared_contexts::LayerSharedContextExamples;
use layout::LayoutExamples;
use layout_content::LayoutContentExamples;
use layout_footer::LayoutFooterExamples;
use layout_header::LayoutHeaderExamples;
use layout_panel::LayoutPanelExamples;
use lightbox::LightboxExamples;
use link::LinkExamples;
use link_provider::LinkProviderExamples;
use list::ListExamples;
use list_item::ListItemExamples;
use media_theme::MediaThemeExamples;
use metadata_list::MetadataListExamples;
use metadata_list_item::MetadataListItemExamples;
use mobile_nav::MobileNavExamples;
use mobile_nav_toggle::MobileNavToggleExamples;
use more_menu::MoreMenuExamples;
use multi_selector::MultiSelectorExamples;
use nav_heading_menu::NavHeadingMenuShowcase;
use nav_heading_menu_item::NavHeadingMenuItemExamples;
use nav_icon::NavIconExamples;
use number_input::NumberInputExamples;
use outline::OutlineExamples;
use overflow_list::OverflowListExamples;
use overlay::OverlayExamples;
use pagination::PaginationExamples;
use popover::PopoverExamples;
use power_search::PowerSearchExamples;
use progress_bar::ProgressBarExamples;
use radio_indicator::RadioIndicatorExamples;
use radio_list::RadioListExamples;
use resize_handle::ResizeHandleExamples;
use scrollable_area::ScrollableAreaExamples;
use section::SectionExamples;
use segmented_control::SegmentedControlExamples;
use segmented_control_item::SegmentedControlItemExamples;
use selectable_card::SelectableCardExamples;
use selector::SelectorExamples;
use selector_option::SelectorOptionExamples;
use side_nav::SideNavExamples;
use side_nav_collapse_button::SideNavCollapseButtonExamples;
use side_nav_heading::SideNavHeadingExamples;
use side_nav_item::SideNavItemExamples;
use side_nav_section::SideNavSectionExamples;
use size_context::SizeContextExamples;
use skeleton::SkeletonExamples;
use slider::SliderExamples;
use spinner::SpinnerExamples;
use stack::StackExamples;
use stack_item::StackItemExamples;
use status_dot::StatusDotExamples;
use step::StepExamples;
use stepper::StepperExamples;
use switch::SwitchExamples;
use syntax_theme::SyntaxThemeExamples;
use tab::TabExamples;
use tab_list::TabListExamples;
use tab_menu::TabMenuExamples;
use table::TableExamples;
use table_header::TableHeaderExamples;
use table_selection_toolbar::TableSelectionToolbarExamples;
use text::TextExamples;
use text_area::TextAreaExamples;
use text_input::TextInputExamples;
use theme::ThemeExamples;
use thumbnail::ThumbnailExamples;
use time_input::TimeInputExamples;
use timer::TimerExamples;
use timestamp::TimestampExamples;
use toast::ToastExamples;
use toggle_button::ToggleButtonExamples;
use toggle_button_group::ToggleButtonGroupExamples;
use token::TokenExamples;
use tokenizer::TokenizerExamples;
use toolbar::ToolbarExamples;
use tooltip::TooltipExamples;
use top_nav::TopNavExamples;
use top_nav_featured_card::TopNavFeaturedCardExamples;
use top_nav_heading::TopNavHeadingExamples;
use top_nav_item::TopNavItemExamples;
use top_nav_mega_menu::TopNavMegaMenuExamples;
use top_nav_mega_menu_item::TopNavMegaMenuItemExamples;
use top_nav_menu::TopNavMenuExamples;
use tree_list::TreeListExamples;
use tree_list_catalog::TreeListCatalogExamples;
use typeahead::TypeaheadExamples;
use typeahead_item::TypeaheadItemExamples;
use use_clickable_container::UseClickableContainerExamples;
use use_container_reveal::UseContainerRevealExamples;
use use_grid_focus::UseGridFocusExamples;
use use_hotkeys::UseHotkeysExamples;
use use_image_mode::UseImageModeExamples;
use use_imperative_dialog::ImperativeDialogExamples;
use use_indicator_focus_ring::UseIndicatorFocusRingExamples;
use use_input_container::UseInputContainerExamples;
use use_input_status_icon::UseInputStatusIconExamples;
use use_interactive_role::UseInteractiveRoleHookUsage;
use use_media_query::UseMediaQueryExamples;
use use_merged_refs::UseMergedRefsExamples;
use use_overflow::UseOverflowExamples;
use v_stack::VStackExamples;
use visually_hidden::VisuallyHiddenExamples;

const FIGTREE: Asset = asset!("/assets/fonts/Figtree-latin.woff2");

fn main() {
    if let Err(err) = link::register_neutral_icons() {
        eprintln!("Showcase icon setup failed: {err}");
        return;
    }
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    if typography_animation::is_requested() {
        return rsx! { typography_animation::TypographyAnimation {} };
    }
    if use_collator::is_requested() {
        return rsx! { use_collator::CollatorProbe {} };
    }
    let mut count = use_signal(|| 0);
    let mut ancestor_count = use_signal(|| 0);
    let mut form_count = use_signal(|| 0);
    let mut is_loading = use_signal(|| false);
    let variants = [
        (ButtonVariant::Primary, "Primary"),
        (ButtonVariant::Secondary, "Secondary"),
        (ButtonVariant::Ghost, "Ghost"),
        (ButtonVariant::Destructive, "Destructive"),
    ];
    let sizes = [
        (ButtonSize::Small, "Small"),
        (ButtonSize::Medium, "Medium"),
        (ButtonSize::Large, "Large"),
    ];

    rsx! {
        document::Title { "Astryx Dioxus Showcase" }
        document::Style { "{STYLES}" }
        document::Style { "@font-face {{font-family:Figtree;src:url('{FIGTREE}') format('woff2');font-style:normal;font-weight:300 900;font-display:swap;}}" }
        document::Style { "
            body {{ font-family: Figtree, system-ui, sans-serif; margin: 0; background: #f8f4ed; }}
            main {{ max-width: 56rem; margin: 3rem auto; padding: 1.5rem; }}
            section {{ margin-block: 2rem; }}
            .showcase-row {{ display: flex; flex-wrap: wrap; align-items: center; gap: 1rem; }}
            .demo-count {{ font-size:12px;line-height:20px;padding:0 6px;border-radius:9999px;background:light-dark(#e2e2e2,#303030);color:light-dark(#1b1b1b,#d4d4d4); }}
            .demo-count--info {{ background:light-dark(#b9d7ff,#88bcff3d);color:light-dark(#003978,#a1caff); }}
            .demo-count--warning {{ background:light-dark(#fae19e,#e2b6233d);color:light-dark(#4b3900,#eec448); }}
        " }
        main { "data-astryx-theme": "astryx",
            h1 { "Astryx Dioxus Showcase" }
            p { "Documented patterns, interaction states, and integrations. See docs/ for each component's verification notes." }
            nav { "aria-label": "Showcase sections",
                a { href: "#button-group-examples", "ButtonGroup examples" }
                " · "
                a { href: "#carousel-examples", "Carousel examples" }
                " · "
                a { href: "#icon-button-examples", "IconButton examples" }
                " · "
                a { href: "#link-examples", "Link examples" }
                " · "
                a { href: "#link-provider-examples", "LinkProvider examples" }
                " · "
                a { href: "#list-examples", "List examples" }
                " · "
                a { href: "#tree-list-examples", "Tree List examples" }
                " · "
                a { href: "#item-examples", "Item examples" }
                " · "
                a { href: "#selector-option-examples", "SelectorOption examples" }
                " · "
                a { href: "#selector-examples", "Selector examples" }
                " · "
                a { href: "#multi-selector-examples", "MultiSelector examples" }
                " · "
                a { href: "#complex-selector-examples", "Complex Selector examples" }
                " · "
                a { href: "#layout-header-examples", "LayoutHeader examples" }
                " · "
                a { href: "#layout-footer-examples", "LayoutFooter examples" }
                " · "
                a { href: "#layout-content-examples", "LayoutContent examples" }
                " · "
                a { href: "#layout-panel-examples", "LayoutPanel examples" }
                " · "
                a { href: "#layout-examples", "Layout examples" }
                " · "
                a { href: "#spinner-examples", "Spinner examples" }
                " · "
                a { href: "#badge-examples", "Badge examples" }
                " · "
                a { href: "#banner-examples", "Banner examples" }
                " · "
                a { href: "#avatar-status-dot-examples", "AvatarStatusDot examples" }
                " · "
                a { href: "#avatar-examples", "Avatar examples" }
                " · "
                a { href: "#avatar-group-overflow-examples", "AvatarGroupOverflow examples" }
                " · "
                a { href: "#avatar-group-examples", "AvatarGroup examples" }
                " · "
                a { href: "#divider-examples", "Divider examples" }
                " · "
                a { href: "#drawer-header-examples", "DrawerHeader examples" }
                " · "
                a { href: "#drawer-examples", "Drawer examples" }
                " · "
                a { href: "#bottom-sheet-examples", "BottomSheet examples" }
                " · "
                a { href: "#bottom-sheet-switcher-examples", "Bottom Sheet Switcher examples" }
                " · "
                a { href: "#lightbox-examples", "Lightbox examples" }
                " · "
                a { href: "#dialog-header-examples", "DialogHeader examples" }
                " · "
                a { href: "#dialog-examples", "Dialog examples" }
                " · "
                a { href: "#alert-dialog-examples", "AlertDialog examples" }
                " · "
                a { href: "#popover-examples", "Popover examples" }
                " · "
                a { href: "#layer-provider-examples", "Layer Provider examples" }
                " · "
                a { href: "#hover-card-examples", "Hover Card examples" }
                " · "
                a { href: "#dropdown-menu-divider-example", "DropdownMenuDivider example" }
                " · "
                a { href: "#dropdown-menu-group-examples", "DropdownMenuGroup examples" }
                " · "
                a { href: "#dropdown-menu-radio-group-examples", "DropdownMenuRadioGroup examples" }
                " · "
                a { href: "#dropdown-menu-checkbox-item-examples", "DropdownMenuCheckboxItem examples" }
                " · "
                a { href: "#dropdown-menu-examples", "DropdownMenu examples" }
                " · "
                a { href: "#dropdown-sub-menu-examples", "Dropdown submenu examples" }
                " · "
                a { href: "#more-menu-examples", "More Menu examples" }
                " · "
                a { href: "#dropdown-menu-item-examples", "DropdownMenuItem examples" }
                " · "
                a { href: "#context-menu-examples", "ContextMenu examples" }
                " · "
                a { href: "#context-menu-item-examples", "ContextMenuItem examples" }
                " · "
                a { href: "#context-menu-group-examples", "ContextMenuGroup examples" }
                " · "
                a { href: "#field-status-examples", "FieldStatus examples" }
                " · "
                a { href: "#field-label-examples", "FieldLabel examples" }
                " · "
                a { href: "#field-examples", "Field examples" }
                " · "
                a { href: "#file-input-examples", "FileInput examples" }
                " · "
                a { href: "#text-area-examples", "TextArea examples" }
                " · "
                a { href: "#text-input-examples", "TextInput examples" }
                " · "
                a { href: "#number-input-examples", "NumberInput examples" }
                " · "
                a { href: "#time-input-examples", "TimeInput examples" }
                " · "
                a { href: "#calendar-examples", "Calendar examples" }
                " · "
                a { href: "#date-input-examples", "DateInput examples" }
                " · "
                a { href: "#date-time-input-examples", "DateTimeInput examples" }
                " · "
                a { href: "#date-range-input-examples", "Date Range Input examples" }
                " · "
                a { href: "#input-group-text-examples", "InputGroupText examples" }
                " · "
                a { href: "#input-group-examples", "InputGroup examples" }
                " · "
                a { href: "#form-layout-examples", "FormLayout examples" }
                " · "
                a { href: "#thumbnail-examples", "Thumbnail examples" }
                " · "
                a { href: "#timer-examples", "Timer examples" }
                " · "
                a { href: "#timestamp-examples", "Timestamp examples" }
                " · "
                a { href: "#code-block-examples", "Code Block examples" }
                " · "
                a { href: "#typeahead-item-examples", "TypeaheadItem examples" }
                " · "
                a { href: "#base-typeahead-examples", "Base Typeahead examples" }
                " · "
                a { href: "#typeahead-examples", "Typeahead examples" }
                " · "
                a { href: "#tokenizer-examples", "Tokenizer examples" }
                " · "
                a { href: "#toast-examples", "Toast examples" }
                " · "
                a { href: "#power-search-examples", "Power Search examples" }
                " · "
                a { href: "#table-header-examples", "TableHeader examples" }
                " · "
                a { href: "#table-footer-examples", "TableBody and TableFooter examples" }
                " · "
                a { href: "#table-examples", "Table examples" }
                " · "
                a { href: "#table-selection-toolbar-examples", "TableSelectionToolbar examples" }
                " · "
                a { href: "#toggle-button-examples", "ToggleButton examples" }
                " · "
                a { href: "#toolbar-examples", "Toolbar examples" }
                " · "
                a { href: "#toggle-button-group-examples", "ToggleButtonGroup examples" }
                " · "
                a { href: "#token-examples", "Token examples" }
                " · "
                a { href: "#breadcrumb-item-examples", "BreadcrumbItem examples" }
                " · "
                a { href: "#breadcrumbs-examples", "Breadcrumbs examples" }
                " · "
                a { href: "#empty-state-examples", "EmptyState examples" }
                " · "
                a { href: "#metadata-list-item-examples", "MetadataListItem examples" }
                " · "
                a { href: "#metadata-list-examples", "MetadataList examples" }
                " · "
                a { href: "#media-theme-examples", "MediaTheme examples" }
                " · "
                a { href: "#theme-examples", "Theme examples" }
                " · "
                a { href: "#syntax-theme-examples", "SyntaxTheme examples" }
                " · "
                a { href: "#tooltip-examples", "Tooltip examples" }
                " · "
                a { href: "#info-tip-examples", "InfoTip examples" }
                " · "
                a { href: "#overlay-examples", "Overlay examples" }
                " · "
                a { href: "#kbd-examples", "Kbd examples" }
                " · "
                a { href: "#skeleton-examples", "Skeleton examples" }
                " · "
                a { href: "#status-dot-examples", "StatusDot examples" }
                " · "
                a { href: "#progress-bar-examples", "ProgressBar examples" }
                " · "
                a { href: "#blockquote-examples", "Blockquote examples" }
                " · "
                a { href: "#card-examples", "Card examples" }
                " · "
                a { href: "#collapsible-examples", "Collapsible examples" }
                " · "
                a { href: "#chat-system-message-examples", "ChatSystemMessage examples" }
                " · "
                a { href: "#chat-send-button-examples", "ChatSendButton examples" }
                " · "
                a { href: "#chat-message-metadata-examples", "ChatMessageMetadata examples" }
                " · "
                a { href: "#chat-message-examples", "ChatMessage examples" }
                " · "
                a { href: "#chat-message-bubble-examples", "ChatMessageBubble examples" }
                " · "
                a { href: "#chat-message-list-examples", "ChatMessageList examples" }
                " · "
                a { href: "#chat-layout-scroll-button-examples", "ChatLayoutScrollButton examples" }
                " · "
                a { href: "#chat-layout-examples", "ChatLayout examples" }
                " · "
                a { href: "#chat-dictation-button-examples", "ChatDictationButton examples" }
                " · "
                a { href: "#chat-composer-drawer-examples", "ChatComposerDrawer examples" }
                " · "
                a { href: "#chat-composer-input-examples", "ChatComposerInput examples" }
                " · "
                a { href: "#chat-composer-examples", "ChatComposer examples" }
                " · "
                a { href: "#chat-tokenized-text-examples", "ChatTokenizedText examples" }
                " · "
                a { href: "#chat-composer-token-element-examples", "ChatComposerTokenElement examples" }
                " · "
                a { href: "#chat-tool-calls-examples", "ChatToolCalls examples" }
                " · "
                a { href: "#aspect-ratio-examples", "AspectRatio examples" }
                " · "
                a { href: "#stack-examples", "Stack examples" }
                " · "
                a { href: "#stack-item-examples", "StackItem examples" }
                " · "
                a { href: "#grid-examples", "Grid examples" }
                " · "
                a { href: "#outline-examples", "Outline examples" }
                " · "
                a { href: "#pagination-examples", "Pagination examples" }
                " · "
                a { href: "#internationalization-examples", "InternationalizationProvider examples" }
                " · "
                a { href: "#tab-examples", "Tab examples" }
                " · "
                a { href: "#tab-menu-examples", "Tab Menu examples" }
                " · "
                a { href: "#resize-handle-examples", "ResizeHandle examples" }
                " · "
                a { href: "#grid-span-examples", "GridSpan examples" }
                " · "
                a { href: "#h-stack-examples", "HStack examples" }
                " · "
                a { href: "#v-stack-examples", "VStack examples" }
                " · "
                a { href: "#visually-hidden-examples", "VisuallyHidden examples" }
                " · "
                a { href: "#center-examples", "Center examples" }
                " · "
                a { href: "#citation-examples", "Citation examples" }
                " · "
                a { href: "#command-palette-empty-examples", "CommandPaletteEmpty examples" }
                " · "
                a { href: "#command-palette-group-examples", "CommandPaletteGroup examples" }
                " · "
                a { href: "#command-palette-input-examples", "CommandPaletteInput examples" }
                " · "
                a { href: "#command-palette-examples", "Command Palette examples" }
                " · "
                a { href: "#command-palette-footer-examples", "CommandPaletteFooter examples" }
                " · "
                a { href: "#command-palette-list-examples", "CommandPaletteList examples" }
                " · "
                a { href: "#command-palette-item-examples", "CommandPaletteItem examples" }
                " · "
                a { href: "#check-indicator-examples", "CheckIndicator examples" }
                " · "
                a { href: "#radio-indicator-examples", "RadioIndicator examples" }
                " · "
                a { href: "#checkbox-indicator-examples", "CheckboxIndicator examples" }
                " · "
                a { href: "#checkbox-input-examples", "CheckboxInput examples" }
                " · "
                a { href: "#switch-examples", "Switch examples" }
                " · "
                a { href: "#segmented-control-examples", "Segmented Control examples" }
                " · "
                a { href: "#step-examples", "Step examples" }
                a { href: "#stepper-examples", "Stepper examples" }
                " · "
                a { href: "#slider-examples", "Slider examples" }
                " · "
                a { href: "#checkbox-list-examples", "CheckboxList examples" }
                " · "
                a { href: "#radio-list-examples", "RadioList examples" }
                " · "
                a { href: "#section-examples", "Section examples" }
                " · "
                a { href: "#side-nav-heading-examples", "SideNavHeading examples" }
                " · "
                a { href: "#side-nav-item-examples", "SideNavItem examples" }
                " · "
                a { href: "#side-nav-examples", "SideNav examples" }
                " · "
                a { href: "#mobile-nav-toggle-examples", "MobileNavToggle examples" }
                " · "
                a { href: "#mobile-nav-examples", "MobileNav examples" }
                " · "
                a { href: "#app-shell-examples", "AppShell examples" }
                " · "
                a { href: "#side-nav-section-examples", "SideNavSection examples" }
                " · "
                a { href: "#side-nav-collapse-button-examples", "SideNavCollapseButton examples" }
                " · "
                a { href: "#top-nav-heading-examples", "TopNavHeading examples" }
                " · "
                a { href: "#top-nav-item-examples", "TopNavItem examples" }
                " · "
                a { href: "#top-nav-examples", "TopNav examples" }
                " · "
                a { href: "#top-nav-mega-menu-examples", "TopNavMegaMenu examples" }
                " · "
                a { href: "#top-nav-menu-examples", "TopNavMenu examples" }
                " · "
                a { href: "#top-nav-featured-card-examples", "TopNavMegaMenuFeaturedCard examples" }
                " · "
                a { href: "#top-nav-mega-menu-item-examples", "TopNavMegaMenuItem examples" }
                " · "
                a { href: "#nav-icon-examples", "NavIcon examples" }
                " · "
                a { href: "#nav-heading-menu-examples", "NavHeadingMenu examples" }
                a { href: "#nav-heading-menu-item-examples", "NavHeadingMenuItem examples" }
                " · "
                a { href: "#overflow-list-examples", "Overflow List examples" }
                " · "
                a { href: "#scrollable-area-examples", "ScrollableArea examples" }
            }
            DocumentedButtonPatterns {}
            section { "aria-labelledby": "variants-heading",
                h2 { id: "variants-heading", "Variants" }
                div { class: "showcase-row",
                    {variants.iter().map(|(variant, label)| rsx! {
                        Button { label: *label, variant: *variant }
                    })}
                }
            }
            section { "aria-labelledby": "sizes-heading",
                h2 { id: "sizes-heading", "Sizes" }
                div { class: "showcase-row",
                    {sizes.iter().map(|(size, label)| rsx! {
                        Button { label: *label, size: *size }
                    })}
                }
            }
            section { "aria-labelledby": "states-heading",
                h2 { id: "states-heading", "Interaction and loading" }
                div { class: "showcase-row", onclick: move |_| ancestor_count += 1,
                    Button { id: "counter", label: format!("Clicked {} times", count()), onclick: move |_| count += 1 }
                    Button { id: "disabled", label: "Disabled", is_disabled: true, onclick: move |_| count += 100 }
                    Button { id: "loading", label: "Save", is_loading: true, loading_label: "Loading" }
                    Button { id: "toggle-loading", label: "Toggle loading", onclick: move |_| is_loading.toggle() }
                    Button { id: "controlled-loading", label: "Controlled loading", is_loading: is_loading(), loading_label: "Loading" }
                    Button {
                        id: "async-action",
                        label: "Async action",
                        loading_label: "Loading",
                        click_action: move |_| -> Pin<Box<dyn Future<Output = ()>>> {
                            Box::pin(async move {
                                count += 1;
                                let _ = document::eval("await new Promise(resolve => setTimeout(resolve, 800)); return true;").await;
                            })
                        },
                    }
                    Button {
                        id: "interruptible-action",
                        label: "Interruptible action",
                        is_interruptible: true,
                        loading_label: "Loading",
                        click_action: move |_| -> Pin<Box<dyn Future<Output = ()>>> {
                            Box::pin(async move {
                                count += 1;
                                let _ = document::eval("await new Promise(resolve => setTimeout(resolve, 800)); return true;").await;
                            })
                        },
                    }
                    Button {
                        id: "prevented-action",
                        label: "Prevented action",
                        onclick: move |event: MouseEvent| event.prevent_default(),
                        click_action: move |_| -> Pin<Box<dyn Future<Output = ()>>> {
                            Box::pin(async move { count += 100; })
                        },
                    }
                }
                p { id: "click-count", "Click count: {count}" }
                p { id: "ancestor-count", "Ancestor clicks: {ancestor_count}" }
            }
            section { "aria-labelledby": "content-heading",
                h2 { id: "content-heading", "Content and width" }
                div { class: "showcase-row",
                    Button { label: "Add", icon: rsx! { span { "aria-hidden": "true", "+" } } }
                    Button { id: "icon-only", label: "Add item", is_icon_only: true, icon: rsx! { span { "aria-hidden": "true", "+" } } }
                    Button { label: "Messages", end_content: rsx! { span { "3" } } }
                    Button { label: "Save changes", strong { "Custom content" } }
                    Button { label: "Floating action", elevation: ButtonElevation::High }
                }
                div { style: "width: 140px; margin-top: 1rem;",
                    Button { id: "truncated", label: "A long label that must truncate", width: "100%" }
                }
            }
            section { "aria-labelledby": "links-heading",
                h2 { id: "links-heading", "Links and forms" }
                div { class: "showcase-row",
                    Button { id: "link", label: "Go to variants", href: "#variants-heading" }
                    Button { id: "disabled-link", label: "Disabled link", href: "#variants-heading", is_disabled: true }
                    Button { id: "busy-link", label: "Busy link", href: "#variants-heading", is_loading: true, loading_label: "Loading" }
                }
                form {
                    id: "demo-form",
                    onsubmit: move |event| { event.prevent_default(); form_count += 1; },
                    Button { id: "submit", label: "Submit", button_type: ButtonType::Submit }
                    Button { id: "disabled-submit", label: "Disabled submit", button_type: ButtonType::Submit, is_disabled: true }
                    Button { id: "busy-submit", label: "Busy submit", button_type: ButtonType::Submit, is_loading: true }
                }
                p { id: "form-count", "Submissions: {form_count}" }
            }
            ButtonContractExamples {}
            CarouselExamples {}
            ButtonGroupExamples {}
            SizeContextExamples {}
            IconExamples {}
            IconButtonExamples {}
            LinkExamples {}
            LinkProviderExamples {}
            ListExamples {}
            ListItemExamples {}
            TreeListExamples {}
            TreeListCatalogExamples {}
            ItemExamples {}
            SelectorOptionExamples {}
            SelectorExamples {}
            MultiSelectorExamples {}
            ComplexSelectorExamples {}
            MetadataListItemExamples {}
            MetadataListExamples {}
            MediaThemeExamples {}
            ThemeExamples {}
            SyntaxThemeExamples {}
            TooltipExamples {}
            InfoTipExamples {}
            OverlayExamples {}
            LayoutHeaderExamples {}
            LayoutFooterExamples {}
            LayoutContentExamples {}
            LayoutPanelExamples {}
            LayoutExamples {}
            SpinnerExamples {}
            BadgeExamples {}
            BannerExamples {}
            AvatarStatusDotExamples {}
            AvatarExamples {}
            AvatarGroupOverflowExamples {}
            AvatarGroupExamples {}
            DividerExamples {}
            DrawerHeaderExamples {}
            DrawerExamples {}
            BottomSheetExamples {}
            BottomSheetSwitcherExamples {}
            LightboxExamples {}
            DialogHeaderExamples {}
            DialogExamples {}
            ImperativeDialogExamples {}
            AlertDialogExamples {}
            PopoverExamples {}
            LayerProviderExamples {}
            LayerDefaultContextExamples {}
            LayerMembershipContextExamples {}
            LayerSharedContextExamples {}
            HoverCardExamples {}
            DropdownMenuGroupExamples {}
            DropdownMenuRadioGroupExamples {}
            DropdownMenuCheckboxItemExamples {}
            DropdownMenuExamples {}
            DropdownSubMenuExamples {}
            DropdownSubMenuStates {}
            MoreMenuExamples {}
            DropdownMenuItemExamples {}
            ContextMenuExamples {}
            ContextMenuItemExamples {}
            ContextMenuGroupExamples {}
            section { id: "dropdown-menu-divider-example", "data-astryx-theme": "neutral",
                h2 { "DropdownMenuDivider" }
                DropdownMenu { label: "Open divider evidence",
                    DropdownMenuItem { label: "Edit" }
                    DropdownMenuDivider { id: "dropdown-menu-divider-demo", "data-testid": "dropdown-menu-divider-evidence" }
                    DropdownMenuItem { label: "Delete", variant: DropdownMenuItemVariant::Destructive }
                }
            }
            FieldStatusExamples {}
            FieldLabelExamples {}
            FieldExamples {}
            FileInputExamples {}
            TextAreaExamples {}
            TextInputExamples {}
            UseHotkeysExamples {}
            UseGridFocusExamples {}
            UseImageModeExamples {}
            UseIndicatorFocusRingExamples {}
            UseContainerRevealExamples {}
            UseMediaQueryExamples {}
            UseMergedRefsExamples {}
            UseOverflowExamples {}
            UseInputContainerExamples {}
            NumberInputExamples {}
            TimeInputExamples {}
            CalendarExamples {}
            DateInputExamples {}
            DateTimeInputExamples {}
            DateRangeInputExamples {}
            InputGroupTextExamples {}
            InputGroupExamples {}
            UseInputStatusIconExamples {}
            FormLayoutExamples {}
            KbdExamples {}
            SkeletonExamples {}
            StatusDotExamples {}
            TextExamples {}
            ThumbnailExamples {}
            TimerExamples {}
            TimestampExamples {}
            CodeBlockExamples {}
            TypeaheadItemExamples {}
            BaseTypeaheadExamples {}
            TypeaheadExamples {}
            TokenizerExamples {}
            ToastExamples {}
            PowerSearchExamples {}
            TableHeaderExamples {}
            TableExamples {}
            TableSelectionToolbarExamples {}
            ToggleButtonExamples {}
            ToolbarExamples {}
            ToggleButtonGroupExamples {}
            TokenExamples {}
            BreadcrumbItemExamples {}
            BreadcrumbsExamples {}
            EmptyStateExamples {}
            HeadingExamples {}
            ProgressBarExamples {}
            BlockquoteExamples {}
            CardExamples {}
            CollapsibleExamples {}
            CollapsibleGroupExamples {}
            ChatSystemMessageExamples {}
            ChatSendButtonExamples {}
            ChatMessageMetadataExamples {}
            ChatMessageExamples {}
            ChatMessageBubbleExamples {}
            ChatMessageListExamples {}
            ChatLayoutScrollButtonExamples {}
            ChatLayoutExamples {}
            ChatDictationButtonExamples {}
            ChatComposerDrawerExamples {}
            ChatComposerInputExamples {}
            ChatComposerExamples {}
            ChatTokenizedTextExamples {}
            ChatComposerTokenElementExamples {}
            ChatToolCallsExamples {}
            ClickableCardExamples {}
            UseClickableContainerExamples {}
            UseInteractiveRoleHookUsage {}
            SelectableCardExamples {}
            AspectRatioExamples {}
            StackExamples {}
            StackItemExamples {}
            GridExamples {}
            OutlineExamples {}
            PaginationExamples {}
            InternationalizationProviderExamples {}
            TabExamples {}
            TabListExamples {}
            TabMenuExamples {}
            ResizeHandleExamples {}
            GridSpanExamples {}
            HStackExamples {}
            VStackExamples {}
            VisuallyHiddenExamples {}
            CenterExamples {}
            CitationExamples {}
            CommandPaletteEmptyExamples {}
            CommandPaletteGroupExamples {}
            CommandPaletteInputExamples {}
            CommandPaletteExamples {}
            CommandPaletteFooterExamples {}
            CommandPaletteListExamples {}
            CommandPaletteItemExamples {}
            CheckIndicatorExamples {}
            RadioIndicatorExamples {}
            CheckboxIndicatorExamples {}
            CheckboxInputExamples {}
            SwitchExamples {}
            SegmentedControlExamples {}
            SegmentedControlItemExamples {}
            StepExamples {}
            StepperExamples {}
            SliderExamples {}
            CheckboxListExamples {}
            CheckboxListItemExamples {}
            RadioListExamples {}
            SectionExamples {}
            SideNavHeadingExamples {}
            SideNavItemExamples {}
            SideNavExamples {}
            MobileNavToggleExamples {}
            MobileNavExamples {}
            AppShellExamples {}
            SideNavSectionExamples {}
            SideNavCollapseButtonExamples {}
            TopNavHeadingExamples {}
            TopNavItemExamples {}
            TopNavExamples {}
            TopNavMegaMenuExamples {}
            TopNavMenuExamples {}
            TopNavFeaturedCardExamples {}
            TopNavMegaMenuItemExamples {}
            NavIconExamples {}
            NavHeadingMenuShowcase {}
            NavHeadingMenuItemExamples {}
            OverflowListExamples {}
            ScrollableAreaExamples {}
        }
    }
}
