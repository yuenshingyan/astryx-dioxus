//! Reusable Astryx components for Dioxus.
//!
//! Include [`STYLES`] once using `document::Style` in your application root.

#[cfg(all(target_arch = "wasm32", feature = "motion-internals"))]
use self::motion_internals as motion;

#[cfg(target_arch = "wasm32")]
pub use gestures::create_pan_gesture;
pub use gestures::{
    PanGesture, PanGestureAxis, PanGestureError, PanGestureEvent, PanGestureOptions,
    PanGestureState, Point as PanGesturePoint,
};

/// Unstable access for the repository's contract probes. Not a component API.
#[cfg(all(target_arch = "wasm32", feature = "motion-internals"))]
#[doc(hidden)]
pub mod motion_probe_support {
    pub use super::private_attributes::reduced_motion;
    pub use super::utils::{dev_warning, flat_tree, node_type, shared_realm};
}

mod alert_dialog;
mod animator;
mod app_shell;
mod aspect_ratio;
mod avatar;
mod avatar_group;
mod badge;
mod banner;
mod blockquote;
mod bottom_sheet;
mod breadcrumbs;
mod button;
mod button_group;
mod calendar;
mod card;
mod carousel;
mod center;
mod chat;
mod checkbox_input;
mod checkbox_list;
mod citation;
mod clickable_card;
mod code;
mod code_block;
mod collapsible;
mod command_palette;
mod compatibility;
mod complex_selector;
mod context_menu;
mod date_input;
mod date_range_input;
mod date_time_input;
mod dialog;
mod divider;
mod drawer;
mod dropdown_menu;
mod empty_state;
mod field;
mod field_status;
mod file_input;
mod form_layout;
mod gestures;
mod grid;
mod h_stack;
mod heading;
mod hooks;
mod hover_card;
mod i18n;
mod icon;
mod icon_button;
mod indicator;
mod info_tip;
mod input_group;
mod interactive_role_context;
mod item;
mod kbd;
#[cfg(target_arch = "wasm32")]
mod keyboard;
mod layer;
mod layout;
mod lightbox;
mod link;
mod list;
mod markdown;
mod metadata_list;
mod mobile_nav;
mod more_menu;
#[cfg(all(target_arch = "wasm32", not(feature = "motion-internals")))]
mod motion;
/// Unstable motion owners for repository probes, available only with the opt-in feature.
#[cfg(all(target_arch = "wasm32", feature = "motion-internals"))]
#[doc(hidden)]
#[path = "motion/mod.rs"]
pub mod motion_internals;
mod multi_selector;
mod nav_icon;
mod nav_menu;
mod number_input;
mod outline;
mod overflow_list;
mod overlay;
mod pagination;
mod popover;
mod power_search;
mod private_attributes;
mod progress_bar;
mod radio_list;
/// Resizable components, reactive regions and server-safe sizing utilities.
pub mod resizable;
mod rich_text;
mod scrollable_area;
mod section;
mod segmented_control;
mod selectable_card;
mod selector;
mod side_nav;
mod size_context;
mod skeleton;
mod slider;
mod spinner;
mod stack;
mod status_dot;
mod stepper;
mod switch;
mod tab_list;
mod table;
mod text;
mod text_area;
mod text_input;
mod theme;
mod themes;
mod thumbnail;
mod time_input;
mod timer;
mod timestamp;
mod toast;
mod toggle_button;
mod token;
mod tokenizer;
mod toolbar;
mod tooltip;
mod top_nav;
mod tree_list;
mod typeahead;
#[path = "utils/use_snap_paging.rs"]
mod use_snap_paging_hook;
#[path = "utils/use_streaming_text.rs"]
mod use_streaming_text_hook;
#[path = "utils/use_typeahead.rs"]
mod use_typeahead_hook;
mod utils;
mod v_stack;
mod visually_hidden;

pub use animator::{
    AnimatorChannel, AnimatorError, AnimatorFuture, AnimatorHandle, AnimatorOptions,
    AnimatorSnapshot, AnimatorValues, create_animator,
};

pub use alert_dialog::{
    AlertDialog, AlertDialogOptions, AlertDialogProps, ImperativeAlertDialog,
    use_imperative_alert_dialog,
};
pub use app_shell::{
    AppShell, AppShellBreakpoint, AppShellMobileConfig, AppShellMobileContent,
    AppShellMobileContext, AppShellMobileNav, AppShellMobileProvider, AppShellMobileProviderProps,
    AppShellMobileState, AppShellProps, AppShellVariant, use_app_shell_mobile,
};
pub use aspect_ratio::{AspectRatio, AspectRatioFit, AspectRatioShape};
pub use avatar::{
    Avatar, AvatarPixelSize, AvatarProps, AvatarShape, AvatarSize, AvatarStatusDot,
    AvatarStatusDotProps, AvatarStatusDotVariant, AvatarTooltip, InvalidAvatarStatusDotVariant,
};
pub use avatar_group::{
    AvatarGroup, AvatarGroupOverflow, AvatarGroupOverflowProps, AvatarGroupProps,
};
pub use badge::{Badge, BadgeLabel, BadgeVariant, InvalidBadgeVariant};
pub use banner::{
    Banner, BannerCollapsible, BannerContainer, BannerProps, BannerStatus, InvalidBannerIdentifier,
};
pub use blockquote::{Blockquote, BlockquoteCite};
pub use bottom_sheet::{
    BottomSheet, BottomSheetHeight, BottomSheetProps, BottomSheetSnapPoint, BottomSheetSwitcher,
    BottomSheetSwitcherProps,
};
pub use breadcrumbs::{
    BreadcrumbItem, BreadcrumbItemProps, Breadcrumbs, BreadcrumbsProps, BreadcrumbsVariant,
    InvalidBreadcrumbsVariant,
};
pub use button::{Button, ButtonAction, ButtonElevation, ButtonSize, ButtonType, ButtonVariant};
pub use button_group::{ButtonGroup, ButtonGroupElevation, ButtonGroupOrientation};
pub use calendar::{
    Calendar, CalendarConstraintDate, CalendarConstraints, CalendarDay, CalendarDays,
    CalendarMonthCount, CalendarNavigation, CalendarProps, CalendarSystem, CalendarYearMonth,
    PlainDate, UseCalendarConstraintsError, UseCalendarConstraintsOptions, UseCalendarDaysError,
    UseCalendarDaysOptions, UseCalendarNavigationError, UseCalendarNavigationOptions,
    use_calendar_constraints, use_calendar_days, use_calendar_navigation,
};
pub use card::{Card, CardVariant, InvalidCardVariant};
pub use carousel::{
    Carousel, CarouselHandle, CarouselProps, CarouselSlide, CarouselWithControls,
    CarouselWithSnapPaging,
};
pub use center::{Center, CenterAxis, CenterProps};
pub use chat::{
    ChatComposer, ChatComposerDrawer, ChatComposerDrawerProps, ChatComposerInput,
    ChatComposerInputHandle, ChatComposerInputProps, ChatComposerProps, ChatComposerToken,
    ChatComposerTokenElement, ChatComposerTokenElementProps, ChatDensity, ChatDictationButton,
    ChatDictationButtonProps, ChatDictationButtonSize, ChatDictationState, ChatLayout,
    ChatLayoutProps, ChatLayoutScrollAction, ChatLayoutScrollButton, ChatLayoutScrollButtonProps,
    ChatLayoutScrollRef, ChatMessage, ChatMessageBubble, ChatMessageBubbleGroup,
    ChatMessageBubbleProps, ChatMessageBubbleVariant, ChatMessageList, ChatMessageListAlign,
    ChatMessageListProps, ChatMessageMetadata, ChatMessageMetadataProps, ChatMessageProps,
    ChatMessageSender, ChatMessageStatus, ChatSendButton, ChatSendButtonProps, ChatSendButtonSize,
    ChatSystemMessage, ChatSystemMessageProps, ChatSystemMessageVariant, ChatTokenizedText,
    ChatTokenizedTextProps, ChatToolCallItem, ChatToolCallStatus, ChatToolCalls,
    ChatToolCallsProps, SpeechRecognition, use_chat_dictation, use_speech_recognition,
};
pub use checkbox_input::{
    CheckboxInput, CheckboxInputChangeAction, CheckboxInputLabelIcon, CheckboxInputProps,
};
pub use checkbox_list::{CheckboxList, CheckboxListItem, CheckboxListItemProps, CheckboxListProps};
pub use citation::{Citation, CitationProps, CitationSource, CitationVariant};
pub use clickable_card::{ClickableCard, ClickableCardError};
pub use code::{Code, CodeColor, CodeProps, CodeSize};
pub use code_block::languages as code_block_languages;
pub use code_block::{
    CodeBlock, CodeBlockContainer, CodeBlockCopyError, CodeBlockHighlightMode, CodeBlockOptions,
    CodeBlockProps, CodeBlockSize, CodeBlockWithLanguage, CodeBlockWithLanguageProps,
    CodeBlockWithOptions, CodeBlockWithOptionsProps, CodeLanguage, CodeToken, CodeTokenKind,
    CodeTokenizer, create_code_language,
};
pub use collapsible::use_collapsible::{
    CollapsibleBehavior, CollapsibleConfig, UseCollapsibleOptions, UseCollapsibleReturn,
    use_collapsible,
};
pub use collapsible::{
    Collapsible, CollapsibleChevronPosition, CollapsibleGroup, CollapsibleGroupDensity,
    CollapsibleGroupProps, CollapsibleGroupValue, CollapsibleProps,
};
pub use command_palette::{
    CommandPalette, CommandPaletteEmpty, CommandPaletteEmptyProps, CommandPaletteFooter,
    CommandPaletteFooterProps, CommandPaletteGroup, CommandPaletteGroupProps, CommandPaletteInput,
    CommandPaletteInputProps, CommandPaletteItem, CommandPaletteItemProps,
    CommandPaletteItemRenderProps, CommandPaletteList, CommandPaletteListProps,
    CommandPaletteOption, CommandPaletteProps, CommandPaletteWithOptions,
    CommandPaletteWithOptionsProps,
};
pub use complex_selector::{
    ComplexSelector, ComplexSelectorChangeAction, ComplexSelectorContent, ComplexSelectorHandle,
    ComplexSelectorProps, ComplexSelectorRenderContent, ComplexSelectorRenderState,
    ComplexSelectorStartIcon, ComplexSelectorTriggerProps, ComplexSelectorVariant,
};
pub use context_menu::{ContextMenu, ContextMenuProps, ContextMenuTriggerAs};
pub use date_input::{
    DateInput, DateInputChangeAction, DateInputConstraint, DateInputEntryError,
    DateInputEntryErrorKind, DateInputFormat, DateInputNativePicker, DateInputPresentation,
    DateInputProps,
};
pub use date_range_input::{DateRange, DateRangeInput, DateRangeInputProps};
pub use date_time_input::{
    DateTimeInput, DateTimeInputChangeAction, DateTimeInputDateConstraint, DateTimeInputProps,
};
pub use dialog::{
    Dialog, DialogHeader, DialogHeaderEdgeCompensation, DialogHeaderProps, DialogPosition,
    DialogProps, DialogPurpose, DialogVariant, ImperativeDialog, ImperativeDialogOptions,
    use_imperative_dialog, use_imperative_dialog_with_options,
};
pub use divider::{
    Divider, DividerLabel, DividerOrientation, DividerVariant, InvalidDividerVariant,
};
pub use drawer::{
    Drawer, DrawerExperimental, DrawerHeader, DrawerHeaderEdgeCompensation, DrawerHeaderProps,
    DrawerProps, DrawerSide,
};
pub use dropdown_menu::{
    DropdownMenu, DropdownMenuAlignment, DropdownMenuButton, DropdownMenuCheckboxItem,
    DropdownMenuCheckboxItem as ContextMenuCheckboxItem, DropdownMenuCheckboxItemProps,
    DropdownMenuCheckboxItemProps as ContextMenuCheckboxItemProps, DropdownMenuDivider,
    DropdownMenuDivider as BreadcrumbMenuDivider, DropdownMenuDivider as ContextMenuDivider,
    DropdownMenuDividerProps, DropdownMenuDividerProps as BreadcrumbMenuDividerProps,
    DropdownMenuDividerProps as ContextMenuDividerProps, DropdownMenuGroup,
    DropdownMenuGroup as ContextMenuGroup, DropdownMenuGroupProps,
    DropdownMenuGroupProps as ContextMenuGroupProps, DropdownMenuItem,
    DropdownMenuItem as ContextMenuItem, DropdownMenuItemData, DropdownMenuItemProps,
    DropdownMenuItemProps as ContextMenuItemProps, DropdownMenuItemTarget, DropdownMenuItemVariant,
    DropdownMenuOption, DropdownMenuPresentation, DropdownMenuProps, DropdownMenuRadioGroup,
    DropdownMenuRadioGroup as ContextMenuRadioGroup, DropdownMenuRadioGroupProps,
    DropdownMenuRadioGroupProps as ContextMenuRadioGroupProps, DropdownMenuRadioItem,
    DropdownMenuRadioItem as ContextMenuRadioItem, DropdownMenuRadioItemProps,
    DropdownMenuRadioItemProps as ContextMenuRadioItemProps, DropdownMenuSubMenu,
    DropdownMenuSubMenuPresentation, DropdownMenuSubMenuProps, DropdownMenuTriggerProps,
};
pub use empty_state::{EmptyState, EmptyStateProps};
pub use field::{
    AutoCapitalize, EnterKeyHint, Field, FieldLabel, FieldLabelProps, FieldProps, FieldStatusInput,
    FieldStatusPlacement, InputMode,
};
pub use field_status::{
    FieldStatus, FieldStatusProps, FieldStatusVariant, InputStatusType, InvalidFieldStatusVariant,
};
pub use file_input::{FileInput, FileInputProps};
pub use form_layout::{
    EntryErrorBehavior, FormLayout, FormLayoutDirection, FormLayoutProps, FormOptionality,
};
pub use grid::{
    Grid, GridAlignment, GridColumns, GridProps, GridRepeat, GridSpan, GridSpanColumns,
    GridSpanProps,
};
pub use h_stack::{HStack, HStackProps};
pub use heading::{Heading, HeadingLevel, HeadingProps, HeadingType, InvalidHeadingLevel};
pub use hooks::use_animator::{UseAnimator, use_animator};
pub use hooks::use_announce::{
    AnnouncePoliteness, UseAnnounce, UseAnnounceOptions, use_announce, use_announce_with_options,
};
pub use hooks::use_clickable_container::{
    ClickableContainerRef, UseClickableContainer, UseClickableContainerOptions,
    use_clickable_container, use_clickable_container_ref,
};
pub use hooks::use_clipboard::{UseClipboard, UseClipboardOptions, use_clipboard};
pub use hooks::use_container_reveal::{
    ContainerRevealOptions, ContainerRevealProps, ContainerRevealState, ContentRevealOptions,
    ContentRevealVisibility, UseContainerReveal, UseContainerRevealOptions, use_container_reveal,
};
pub use hooks::use_dev_warning::{use_dev_warning, use_dev_warning_when};
pub use hooks::use_entry_animation::{
    EntryAnimationPreset, EntryAnimationStyle, use_entry_animation, use_entry_animation_scope,
};
pub use hooks::use_focus_trap::{UseFocusTrap, UseFocusTrapOptions, use_focus_trap};
pub use hooks::use_grid_focus::{
    GridFocusElement, GridFocusNavigation, UseGridFocus, UseGridFocusOptions, use_grid_focus,
};
pub use hooks::use_hotkeys::{Hotkey, HotkeyEvent, use_hotkeys};
pub use hooks::use_image_mode::{
    ImageMode, ImageSampleRegion, UseImageModeOptions, use_image_mode,
};
pub use hooks::use_indicator_focus_ring::{
    IndicatorFocusProps, UseIndicatorFocusRing, UseIndicatorFocusRingOptions,
    use_indicator_focus_ring,
};
pub use hooks::use_input_container::{
    UseInputContainer, UseInputContainerOptions, use_input_wrapper as use_input_container,
};
pub use hooks::use_input_status_icon::{
    InputStatusVariant, UseInputStatusIcon, UseInputStatusIconOptions, use_input_status_icon,
};
pub use hooks::use_interactive_role::{InteractiveRole, use_interactive_role};
pub use hooks::use_keyboard_hint::{
    KeyboardHintOrientation, UseKeyboardHint, UseKeyboardHintOptions, use_keyboard_hint,
};
pub use hooks::use_list_focus::{
    ListFocusItem, ListFocusOrientation, UseListFocus, UseListFocusOptions, use_list_focus,
};
pub use hooks::use_long_press::{
    LongPressPoint, UseLongPress, UseLongPressOptions, use_long_press,
};
pub use hooks::use_media_query::use_media_query;
pub use hooks::use_menu_press::{
    MenuPressElement, MenuPressPointerType, MenuPressRelease, UseMenuPress, UseMenuPressOptions,
    is_menu_press_activation, use_menu_press,
};
pub use hooks::use_merged_refs::{
    MergedRef, MergedRefsCallback, MountedRef, MountedRefCallback, use_merged_refs,
};
pub use hooks::use_overflow::standalone::{
    UseOverflow, UseOverflowBehavior, UseOverflowOptions, use_overflow,
};
pub use hooks::use_pan_gesture::{UsePanGesture, use_pan_gesture};
#[cfg(target_arch = "wasm32")]
#[doc(hidden)]
pub use hooks::use_press_feedback::cancel_registered_press_for_probe;
pub use hooks::use_press_feedback::{
    INTERACTION_OVERLAY_CSS, UsePressFeedback, use_local_press_feedback as use_press_feedback,
};
pub use hooks::use_scroll_lock::use_scroll_lock;
pub use hooks::use_scroll_overflow::{UseScrollOverflow, use_scroll_overflow};
pub use hooks::use_scrollable_area::{
    ScrollAxisState, ScrollKeyboardAccess, ScrollableAreaState, UseScrollableArea,
    UseScrollableAreaOptions, use_standalone_scrollable_area as use_scrollable_area,
};
pub use hooks::use_tree_focus::{TreeFocusItem, UseTreeFocus, UseTreeFocusOptions, use_tree_focus};
pub use hover_card::{
    ControlledHoverCard, ControlledHoverCardProps, HoverCard, HoverCardEvents,
    HoverCardFocusTrigger, HoverCardHandle, HoverCardIndication, HoverCardOptions, HoverCardProps,
    HoverCardRenderProps, HoverCardTouchTrigger, HoverCardWithOptions, HoverCardWithOptionsProps,
    use_hover_card, use_hover_card_with_events,
};
pub use i18n::use_locale::use_locale;
pub use i18n::{
    Collator, CollatorCaseFirst, CollatorError, CollatorLocaleMatcher, CollatorOptions,
    CollatorSensitivity, CollatorUsage, InternationalizationProvider,
    InternationalizationProviderProps, MessagesByLocale, TextDirection, use_collator,
    use_direction,
};
pub use icon::{
    Icon, IconDefaultSizeContext, IconDefaultSizeProvider, IconEntry, IconFactory, IconRequest,
    IconSize, IconSource, InvalidIconName, get_extended_icon, register_icons, use_icon,
    use_icon_size,
};
pub use icon_button::IconButton;
pub use indicator::{
    CheckIndicator, CheckIndicatorProps, CheckIndicatorState, CheckboxIndicator,
    CheckboxIndicatorProps, CheckboxIndicatorState, IndicatorSize, RadioIndicator,
    RadioIndicatorProps, RadioIndicatorState,
};
pub use info_tip::{InfoTip, InfoTipProps, InfoTipSize};
pub use input_group::{InputGroup, InputGroupProps, InputGroupText, InputGroupTextProps};
pub use interactive_role_context::{
    InteractiveRoleContext, InteractiveRoleProvider, use_interactive_role_context,
};
pub use item::{Item, ItemAlign, ItemDensity, ItemLabel, ItemLayout, ItemProps, ItemTag};
pub use kbd::{Kbd, KbdError, KbdText};
pub use layer::{
    ContextLayer, ContextLayerOptions, ContextLayerRenderProps, FixedLayer, FixedLayerOptions,
    FixedLayerRenderProps, LayerAlignment, LayerContentBoundary, LayerDepthProvider,
    LayerDepthProviderProps, LayerError, LayerInset, LayerOptions, LayerPlacement,
    LayerPositioning, LayerProvider, LayerProviderProps, LayerTag, use_layer,
};
pub use layout::{
    Layout, LayoutContent, LayoutContentProps, LayoutFooter, LayoutFooterProps, LayoutHeader,
    LayoutHeaderProps, LayoutHeight, LayoutPanel, LayoutPanelProps, LayoutProps,
};
pub use lightbox::{
    Lightbox, LightboxItem, LightboxMedia, LightboxMediaType, LightboxProps, LightboxSource,
    LightboxTriggerProps, LightboxWithOptions, LightboxWithOptionsProps, UseLightbox,
    UseLightboxOptions, use_lightbox,
};
#[cfg(target_arch = "wasm32")]
pub use link::LinkifyRegexError;
pub use link::{
    Link, LinkComponent, LinkComponentType, LinkDownload, LinkProvider, LinkRenderProps,
    LinkRouterDestination, LinkRouterDestinationValue, LinkifyCaptures, LinkifyError, LinkifyMatch,
    LinkifyNode, LinkifyPattern, UseLinkifyOptions, linkify, use_link_component, use_linkify,
    use_safe_link_component,
};
pub use list::{List, ListDensity, ListEdge, ListItem, ListItemProps, ListMarkerStyle, ListProps};
pub use markdown::{
    Markdown, MarkdownAutolink, MarkdownCitationRenderProps, MarkdownCodeRenderProps,
    MarkdownComponents, MarkdownContentAlign, MarkdownDensity, MarkdownHeadingRenderProps,
    MarkdownImageRenderProps, MarkdownLinkRenderProps, MarkdownMathRenderProps, MarkdownProps,
    decode_markdown_character_references,
};
pub use metadata_list::{
    MetadataList, MetadataListColumns, MetadataListItem, MetadataListItemProps,
    MetadataListLabelConfig, MetadataListLabelPosition, MetadataListOrientation, MetadataListProps,
};
pub use mobile_nav::{
    MobileNav, MobileNavProps, MobileNavSide, MobileNavToggle, MobileNavToggleProps,
};
pub use more_menu::{MoreMenu, MoreMenuProps};
pub use multi_selector::{
    MultiComboboxCell, MultiSelector, MultiSelectorProps, UseMultiCombobox,
    UseMultiComboboxOptions, use_multi_combobox,
};
pub use nav_icon::{NavIcon, NavIconProps};
pub use nav_menu::{
    NavHeadingMenu, NavHeadingMenuItem, NavHeadingMenuItemProps, NavHeadingMenuProps,
};
pub use number_input::{NumberInput, NumberInputProps};
pub use outline::{Outline, OutlineDensity, OutlineItem, OutlineProps, use_outline_from_dom};
pub use overflow_list::{
    OverflowCollapseFrom, OverflowItem, OverflowList, OverflowListProps,
    OverflowListWithNotifications, OverflowListWithNotificationsProps,
};
pub use overlay::{
    Overlay, OverlayAlign, OverlayPosition, OverlayProps, OverlayScrimMode, OverlayShowOn,
};
pub use pagination::{
    Pagination, PaginationChangeAction, PaginationDisplay, PaginationPageHref, PaginationProps,
    PaginationSize, PaginationVariant, PaginationWithOptions, PaginationWithOptionsProps,
};
pub use popover::{Popover, PopoverProps, PopoverTriggerRenderProps};
pub use popover::{PopoverAlignment, PopoverRole};
pub use power_search::{
    PowerSearch, PowerSearchChange, PowerSearchChangeType, PowerSearchChoice, PowerSearchClause,
    PowerSearchConfig, PowerSearchConfiguredField, PowerSearchConfiguredOperator,
    PowerSearchCustomEditorProps, PowerSearchDateRange, PowerSearchEditorKind, PowerSearchEntity,
    PowerSearchField, PowerSearchFieldDefinition, PowerSearchFieldType, PowerSearchFilter,
    PowerSearchFilterValue, PowerSearchHandle, PowerSearchNumberOptions, PowerSearchOperator,
    PowerSearchOperatorLabel, PowerSearchPresentation, PowerSearchProps, PowerSearchRangePart,
    PowerSearchRelativeUnit, PowerSearchResultCount, PowerSearchRow, PowerSearchRowValue,
    PowerSearchStartIcon, PowerSearchStringSource, PowerSearchValue, PowerSearchValueKind,
    PowerSearchWithConfig, PowerSearchWithConfigProps, UsePowerSearchConfig,
    create_power_search_config, use_power_search_config,
};
pub use progress_bar::{
    InvalidProgressBarVariant, ProgressBar, ProgressBarError, ProgressBarMark, ProgressBarState,
    ProgressBarVariant,
};
pub use radio_list::{
    RadioList, RadioListItem, RadioListItemProps, RadioListOrientation, RadioListProps,
};
pub use resizable::{
    ResizableOptions, ResizableRegion, ResizeCollapseControl, ResizeDirection, ResizeHandle,
    ResizeHandlePosition, ResizeHandleProps, ResizeHandleWithOptions, ResizeHandleWithOptionsProps,
    ResizePercentLimit, ResizePillPlacement, ResizeSize, UseResizableSingleConfig, percent, pixel,
    use_resizable, use_resizable_single,
};
pub use rich_text::{
    RichTextMarkdownExtension, RichTextMarkdownSource, RichTextNode, RichTextNodeValue,
    RichTextView, RichTextViewError, RichTextViewProps, use_rich_text_view_namespace,
};
pub use scrollable_area::{
    ScrollAxis, ScrollOverscroll, ScrollableArea, ScrollableAreaProps, ScrollableAreaRole,
    ScrollableAreaStickyContainment,
};
pub use section::{InvalidSectionVariant, Section, SectionDivider, SectionProps, SectionVariant};
pub use segmented_control::{
    SegmentedControl, SegmentedControlItem, SegmentedControlItemProps, SegmentedControlLayout,
    SegmentedControlProps,
};
pub use selectable_card::{SelectableCard, SelectableCardError, SelectableCardProps};
pub use selector::{
    Selector, SelectorChoice, SelectorEntry, SelectorIndicatorPosition, SelectorOption,
    SelectorOptionData, SelectorOptionProps, SelectorPresentation, SelectorProps,
    SelectorStatusVariant, SelectorVariant, SelectorWithOptions, SelectorWithOptionsProps,
};
pub use side_nav::{
    SideNav, SideNavCollapseButton, SideNavCollapseButtonProps, SideNavControlledCollapsible,
    SideNavHeading, SideNavHeadingProps, SideNavItem, SideNavItemProps, SideNavProps,
    SideNavSection, SideNavSectionProps,
};
pub use size_context::{ElementSize, SizeContext, SizeProvider, use_size};
pub use skeleton::{Skeleton, SkeletonError, SkeletonLength, SkeletonRadius};
pub use slider::{
    Slider, SliderMark, SliderOrientation, SliderProps, SliderRange, SliderRangeProps,
    SliderValueDisplay, SliderWithOptions, SliderWithOptionsProps,
};
pub use spinner::{Spinner, SpinnerError, SpinnerShade, SpinnerSize};
pub use stack::{
    Stack, StackAlignment, StackCrossAlignment, StackDirection, StackElement, StackItem,
    StackItemCrossAlignSelf, StackItemProps, StackItemRoot, StackItemSize, StackMainAlignment,
    StackProps, StackRenderProps, StackWrap,
};
pub use status_dot::{
    InvalidStatusDotVariant, StatusDot, StatusDotError, StatusDotIcon, StatusDotVariant,
};
pub use stepper::{
    Step, StepIndicatorPreset, StepProps, StepStatus, Stepper, StepperCollapsedVariant,
    StepperDensity, StepperHorizontalOptions, StepperIndicatorPosition, StepperOrientation,
    StepperProps,
};
pub use switch::{
    Switch, SwitchChangeAction, SwitchLabelPosition, SwitchLabelSpacing, SwitchProps,
};
pub use tab_list::{
    Tab, TabList, TabListMode, TabListProps, TabMenu, TabMenuOption, TabMenuProps, TabMode,
    TabProps,
};
pub use table::{
    ColumnSettingsOption, InvalidTableSelectionData, InvalidTableTreeData, Table, TableBody,
    TableBodyModifier, TableBodyProps, TableCell, TableCellProps, TableCellScope, TableColumn,
    TableColumnResize, TableColumnSettings, TableColumnSettingsState, TableColumnWidth, TableData,
    TableDataRow, TableDensity, TableDividers, TableFilterFieldRef, TableFilterState,
    TableFilterValue, TableFilterVariant, TableFilteringPlugin, TableFooter, TableFooterProps,
    TableGroupedRows, TableHeader, TableHeaderCell, TableHeaderCellProps, TableHeaderProps,
    TableInfiniteScroll, TableLoadFailed, TablePagination, TablePaginationAlign,
    TablePaginationPosition, TablePaginationTotal, TablePaginationVariant, TablePlugins,
    TableProps, TableResizeColumn, TableResizeWidths, TableRow, TableRowIndex, TableRowIndexKey,
    TableRowModel, TableRowProps, TableRowStatus, TableRowStatusColor, TableRowStatusGetter,
    TableRowStatusPlugin, TableSelectAll, TableSelectItem, TableSelectItemCallback,
    TableSelectionCallbacks, TableSelectionIdKey, TableSelectionPlugin, TableSelectionPredicate,
    TableSelectionProperties, TableSelectionRowLabel, TableSelectionState, TableSelectionSummary,
    TableSelectionToolbar, TableSelectionToolbarProps, TableSelectionUpdate,
    TableSemanticRowStatus, TableSharedData, TableSortComparator, TableSortDirection,
    TableSortEntry, TableSortHeaderCell, TableSortHeaderCellProps, TableSortOwnership,
    TableSortState, TableSortValue, TableSortable, TableStickyColumns, TableTextOverflow,
    TableTreeChildren, TableTreeData, TableTreeExpandAllControl, TableTreeExpandedIds,
    TableTreeExpansion, TableTreeIdKey, TableTreeIdProperties, TableTreeIndent, TableTreeOwnership,
    TableTreeRowMeta, TableTreeSiblingSorter, TableVerticalAlign, UseTableColumnResizeConfig,
    UseTableColumnSettingsConfig, UseTableColumnSettingsStateConfig, UseTableFilterStateResult,
    UseTableFilteringConfig, UseTableGroupedRowsConfig, UseTableGroupedRowsResult,
    UseTablePaginationConfig, UseTableRowIndexConfig, UseTableRowStatusConfig,
    UseTableSelectionConfig, UseTableSelectionStateConfig, UseTableSelectionStateResult,
    UseTableSortableConfig, UseTableSortableStateConfig, UseTableSortableStateResult,
    UseTableStickyColumnsConfig, UseTableTreeDataConfig, UseTableTreeStateConfig,
    UseTableTreeStateResult, use_table_column_resize, use_table_column_settings,
    use_table_column_settings_state, use_table_filter_state, use_table_filtering,
    use_table_grouped_rows, use_table_infinite_scroll, use_table_pagination, use_table_row_index,
    use_table_row_status, use_table_selection, use_table_selection_state, use_table_sortable,
    use_table_sortable_state, use_table_sticky_columns, use_table_tree_data, use_table_tree_state,
};
pub use text::{Text, TextTag, Truncation, use_truncation};
pub use text_area::{TextArea, TextAreaProps};
pub use text_input::{TextInput, TextInputChangeAction, TextInputProps, TextInputType};
pub use theme::{
    InvalidSyntaxColor, InvalidThemeName, MediaTheme, MediaThemeFallback, MediaThemeMode,
    MediaThemeProps, ResolvedTheme, ResolvedThemeMode, SyntaxColor, SyntaxTheme,
    SyntaxThemeDefinition, SyntaxThemePreset, SyntaxThemeProps, SyntaxTokenValue, Theme, ThemeMode,
    ThemeName, ThemeProps, get_registered_theme, get_registered_themes, register_theme,
    resolve_theme_tokens,
};
pub use theme::{
    InvalidTextName, TextColor, TextDisplay, TextJustify, TextSize, TextType, TextWeight, TextWrap,
    WordBreak,
};
pub use thumbnail::{Thumbnail, ThumbnailProps, ThumbnailRemoveVisibility};
pub use time_input::{
    TimeInput, TimeInputChangeAction, TimeInputEntryError, TimeInputEntryErrorKind,
    TimeInputHourFormat, TimeInputNativePicker, TimeInputPresentation, TimeInputProps,
};
pub use timer::{Timer, TimerFormat, TimerProps};
pub use timestamp::{
    Timestamp, TimestampFormat, TimestampProps, TimestampTooltipEntry, TimestampTooltipFormat,
    TimestampValue, TimestampWithOptions, TimestampWithOptionsProps,
};
pub use toast::{
    ShowToastFn, Toast, ToastCollisionBehavior, ToastContentRenderFn, ToastContentRenderProps,
    ToastDismissFn, ToastDismissReason, ToastInset, ToastOptions, ToastPosition, ToastProps,
    ToastType, ToastViewport, ToastViewportProps, use_toast,
};
#[doc(hidden)]
pub use toast::{use_demo_toast_row, use_demo_toast_viewport};
pub use toggle_button::{
    ToggleButton, ToggleButtonGroup, ToggleButtonGroupProps, ToggleButtonGroupSelection,
    ToggleButtonPressedChangeAction, ToggleButtonProps,
};
pub use token::{InvalidTokenColor, Token, TokenColor, TokenProps, TokenSize};
pub use tokenizer::{
    Tokenizer, TokenizerChange, TokenizerEdit, TokenizerHandle, TokenizerListboxRenderProps,
    TokenizerMenu, TokenizerOverflowBehavior, TokenizerProps, TokenizerSearchFuture,
    TokenizerSearchRequest, TokenizerSearchSource, TokenizerStatusVariant,
    TokenizerTokenRenderProps, TokenizerWithClear, TokenizerWithOptions, TokenizerWithOptionsProps,
};
pub use toolbar::{Toolbar, ToolbarOrientation, ToolbarProps};
pub use tooltip::{Tooltip, TooltipHandle, TooltipProps, TooltipRenderOptions, use_tooltip};
pub use top_nav::{
    TopNav, TopNavHeading, TopNavHeadingProps, TopNavItem, TopNavItemProps, TopNavMegaMenu,
    TopNavMegaMenuFeaturedCard, TopNavMegaMenuFeaturedCardProps, TopNavMegaMenuItem,
    TopNavMegaMenuItemProps, TopNavMegaMenuProps, TopNavMenu, TopNavMenuItemData, TopNavMenuProps,
    TopNavProps, TopNavRenderMode, TopNavRenderProvider, TopNavRenderProviderProps,
};
pub use tree_list::{
    TreeList, TreeListDensity, TreeListItemData, TreeListProps, TreeListRowOptions,
    TreeListRowStyle, TreeListVariant, TreeListWithOptions,
};
pub use typeahead::{
    BaseTypeahead, BaseTypeaheadOption, BaseTypeaheadProps, CreateStaticSourceOptions,
    StaticSourceKeywords, StaticSourceScopeError, StaticTypeaheadSource, Typeahead,
    TypeaheadDialogRenderProps, TypeaheadHandle, TypeaheadItem, TypeaheadItemContent,
    TypeaheadItemProps, TypeaheadListboxRenderProps, TypeaheadMenu, TypeaheadOption,
    TypeaheadProps, TypeaheadSearchContext, TypeaheadSearchResult, TypeaheadSearchSource,
    TypeaheadStatusPlacement, TypeaheadWithOptions, TypeaheadWithOptionsProps,
    create_static_source, create_static_source_with_options,
};

pub use use_snap_paging_hook::{SnapPages, SnapPaging, SnapPagingOptions, use_snap_paging};
pub use use_streaming_text_hook::{
    StreamingTextSpeed, UseStreamingTextOptions, use_streaming_text,
};
pub use use_typeahead_hook::{UseTypeahead, UseTypeaheadOptions, use_typeahead};
pub use utils::dev_warning::dev_warn;
pub use utils::types::{Elevation, SizeValue, SizeValueError, SpacingStep};
pub use v_stack::{VStack, VStackProps};
pub use visually_hidden::{
    VisuallyHidden, VisuallyHiddenElement, VisuallyHiddenProps, VisuallyHiddenRenderProps,
};

pub use chat::{ChatDictation, ChatDictationOptions, use_metered_chat_dictation};

pub use date_range_input::{
    DateRangeChangeAction, DateRangeConstraint, DateRangePreset, DateRangeStatusVariant,
    DateRangeWeekStart,
};

// Compatibility spellings of provisional APIs. Core code uses upstream owners.
pub use compatibility::{
    ButtonEnvironment, ButtonEnvironmentContext, ButtonEnvironmentProvider, use_button_environment,
};
pub use link::{
    ButtonLinkProvider, LinkComponentType as ButtonLinkRenderer, LinkRenderProps as ButtonLinkProps,
};
pub use size_context::{ElementSize as ControlSize, SizeContext as ButtonSizeContext};

/// Base styles and design tokens. Include once in your application root.
pub const STYLES: &str = include_str!("../assets/astryx.css");
