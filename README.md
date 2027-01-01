# Astryx Dioxus

Reusable Astryx UI components for Dioxus 0.7.

The Rust browser factory `create_pan_gesture` reports horizontal, vertical, or
unrestricted drags from touch, mouse, and pen input. Its owned handle cancels an
active drag and removes its attachment on destruction. Run
`dx serve --example pan_gesture --web --port 8297` for the standalone example.
The `use_pan_gesture` hook owns mounted attachment, committed callback updates,
axis and node replacement, and silent unmount cleanup. Its `UsePanGesture` handle
reports recoverable attachment errors. The example includes a hook-owned surface
with axis, visibility, and node-replacement controls. This does not complete the
full gesture migration.

The `use_animator` hook wraps the existing animator factory with component-owned
attachment and cleanup. Its handle exposes animation, coast, immediate-value,
reading, and stop operations without exposing destruction. Replacing or removing
the mounted HTML element resets the model to rest. `examples/use_animator.rs`
contains a standalone application with animation and surface-replacement controls.

`use_keyboard_hint` teaches a composite's arrow navigation once per mounted
instance. Bind its mounted, focus, blur and key handlers to the container and
render its hint element unconditionally. Keyboard focus reveals the shared
anchored surface; internal focus reanchors it. Arrows, Escape, focus leaving,
or an explicitly supplied timeout spend the hint. There is no default timeout.
`examples/use_keyboard_hint.rs` composes it with the existing roving-focus hook.

[Static Typeahead sources](docs/create-static-source-port.md) provide pure label/keyword
search and explicit, scope-checked adaptation to the existing Typeahead API.
The additive [source-backed palette](docs/command-palette-source-port.md) now
uses that API with grouping, controlled picker state and cancellable pending
requests. These prerequisites do not complete CommandPalette or Group migration.

## Status

Button implements the upstream variants, sizes, loading/actions, slots,
tooltips, touch behavior, link/form modes, and shared size/icon/spinner/group
integration. The showcase includes the documented Button patterns and a locally
bundled Figtree font. See [Button implementation and verification](docs/button-port.md)
for source references, tested behavior, API adapters, and verification boundaries.
The [component checklist](COMPONENT_CHECKLIST.md) records verification separately;
ButtonGroup now implements connected geometry, inherited sizing/disabled state,
shared elevation, roving focus, layer isolation, and touch/pen tracking. All three
named patterns and interactive regression cases are in the showcase; see
[ButtonGroup verification](docs/button-group-port.md). IconButton's standalone
audit now covers its thin Button API, five named examples, inherited theme aspect,
state/geometry matrix, and native interactions; see
[IconButton verification](docs/icon-button-port.md). Link adds native/action/disabled
forms, safe optional destinations, external announcements, typography/clamping,
provider routing, linkification, and all six named patterns; see
[Link verification](docs/link-port.md). `LinkRenderProps.href` is now `Option<String>`
(an approved API correction); native attribute forwarding still works, while
string-specific router logic must handle `None`. Spinner now covers standalone
labels, all four original examples, shared announcements, theme geometry, and
batched compositor motion; see [Spinner verification](docs/spinner-port.md).
Badge adds all 14 tones, extensible theme names, static scalar/rich labels,
truncation, bidirectional isolation and all four original patterns; see
[Badge verification](docs/badge-port.md). Divider adds named separators, both
axes/weights, logical full bleed and all four original patterns; see
[Divider verification](docs/divider-port.md). Kbd adds platform-aware keycaps,
spoken/localized shortcut names and all four original display-only patterns;
see [Kbd verification](docs/kbd-port.md). Skeleton adds CSS-only loading shapes,
all seven radii, staggered compositor-safe opacity pulses, contrast/motion
preferences and all four original patterns; see [Skeleton verification](docs/skeleton-port.md).
StatusDot adds five extensible tones, caller icons, all four original patterns,
and spec-led standalone/nested explanatory tooltips; its approved custom fallback,
forced-color treatment and preserved pulse-contrast findings are recorded in
[StatusDot verification](docs/status-dot-port.md). ProgressBar adds determinate/unknown
progress, localized values, explanatory marks, theme-timed retargeting and all five
original patterns. Approved graphic boundaries/custom fallback and retained disabled-marker
findings are recorded in [ProgressBar verification](docs/progress-bar-port.md).
Card adds the static surface, all thirteen tones/four elevations, shared sizing/spacing,
corrected applied-padding publication and six static patterns plus the phone-row example;
see [Card verification](docs/card-port.md). ClickableCard adds native action/navigation,
independent nested controls, disabled focusability and all three original patterns;
see [ClickableCard verification](docs/clickable-card-port.md) for callback adaptations,
spec-led press corrections and retained contrast findings. SelectableCard adds controlled
native input behavior, released layer capture and all three original patterns; shared
press/event integration, the private native-radio proof and the approved forced-color
selection cue are verified. See [SelectableCard verification](docs/selectable-card-port.md)
for callback adaptations, source-palette findings and verification boundaries.
Semantic inline Code now has closed color/inherited-size props, native root events,
shared typography tokens and an offline four-pattern example; see
[Code verification](docs/code-port.md). Shared Text/Heading frame integration and
unrun engine/device/screen-reader checks remain explicitly separate.
Text adds shared post-layout/content truncation measurement, placement and offline
source-derived Text-only examples. The approved shared follow-up adds retained
first-interest tooltips, owned descriptions, actual-trigger focus gating and
completed touch/pen toggling while preserving Button's undescribed cut-label path.
Private truncation presentation uses independently downloaded Dioxus assets,
native CSS anchors, source body typography and reduced-motion/exit semantics;
see [presentation verification](docs/tooltip-presentation.md) for the tested internal
subset and remaining full Tooltip/Layer limits. Text is not marked complete.
See [Text verification](docs/text-port.md).
[TokenizerWithOptions](docs/tokenizer-port.md#configurable-inline-field) extends the
original local-search Tokenizer with a configurable inline field, async sources,
creation, overflow, and custom menus. Touch-sheet presentation remains open.
Blockquote adds semantic quotes with shallow author/source attribution, logical
RTL rules, and all three original patterns including existing Card testimonials;
see [Blockquote verification](docs/blockquote-port.md) for source-derived offline
comparisons and evidence boundaries.
AspectRatio adds required numeric ratios, both clipping shapes, optional child fit,
responsive CSS overrides and all six original patterns using offline replacement
artwork; see [AspectRatio verification](docs/aspect-ratio-port.md) for pinned-source
comparisons and remaining release/asset boundaries.
Grid adds native fixed and responsive tracks, gap overrides, and five showcase patterns.
See [Grid verification](docs/grid-port.md) for tested behavior and demo adaptations.
[GridSpan](docs/grid-span-port.md) adds numeric, full-width, and row spans with both original showcase patterns.
[Center](docs/center-port.md) adds flex-axis centering and logical padding with all three original patterns.
[Section](docs/section-port.md) adds themeable surfaces, dividers, and nested padding with all three original patterns.
[LayoutHeader](docs/layout-header-port.md) and [LayoutFooter](docs/layout-footer-port.md) add header and footer bands with inherited padding, a content-width cap, and optional dividers.
[CheckIndicator](docs/check-indicator-port.md) adds a decorative selection mark and a same-size replacement slot.
[RadioIndicator](docs/radio-indicator-port.md) adds a decorative radio circle with a replaceable selection dot.
[CheckboxIndicator](docs/checkbox-indicator-port.md) adds a decorative checkbox with checked and mixed marks and a replacement slot.
[AvatarStatusDot](docs/avatar-status-dot-port.md) supports standalone dots; Avatar integration remains open.
Stack implements axis/alias resolution, shared token gaps, local logical padding,
sizing precedence, wrapping, scrolling and caller-rendered native roots. Its SSR and
offline source-derived comparisons plus actual published captures/isolated layout
replay are recorded in [Stack verification](docs/stack-port.md). Private upstream-owned
Token and Avatar slices and the public [StackItem](docs/stack-item-port.md) render the original patterns, including named Avatar
keyboard/hover tooltips and observable published action messages. Actual Rust screenshots,
intrinsic geometry and paint are compared against captured Neutral-dark originals;
a same-node raster control isolates the historical transform-induced differences.
Layout-positioned screenshots are identical for Directions and differ by at most one
channel level for Alignment/Fill. The [private Stack Toast slice](docs/stack-toast-port.md)
presents the published action messages; its open geometry, paint and selected interactions
are checked in Chrome. This does not complete public Toast, Token, Avatar,
Grid or Layout migrations.
Supporting layer-boundary
utilities do not complete the standalone Layer migration. Unrelated components
and unrun audits are not marked complete.
Heading now has native h1–h6, independent display types/weight/outline controls,
all four original Heading patterns plus TextHeadingLevels, and focused SSR/offline
Chromium evidence. It shares Text’s retained tooltip lifecycle and opt-in animation
callbacks and demand-loaded private presentation; remaining verification limits
are documented in [Heading verification](docs/heading-port.md).
[Date Range Input](docs/date-range-input-port.md) now replaces the native endpoints
listed under Layout with a Gregorian calendar popover, controlled range selection,
and caller-supplied presets. Calendar-system selection and source parity verification
remain open.
The [integration ledger](docs/component-integration.md) records verified recovery
of preserved changes for 223 of 261 inventory entries; 38 remain outside integration.
The eight [createAnimator detail contracts](docs/prerequisite-implementation/createAnimator.json)
are locally accepted, including its actual named showcase and eight exact original-runtime captures.
The five [TopNavMenu details](docs/prerequisite-implementation/TopNavMenu-acceptance.json)
are also locally accepted after the preserved rendering failure passed its unchanged gate.
This is not migration completion. Independent appearance, device, speech and parent
review gates remain separate, including for integrated entries.
The [useKeyboardHint audit](docs/use-keyboard-hint-audit.md) records its missing
shared Layer prerequisites. The [shared dismissal prerequisite](docs/shared-layer-dismissal-port.md)
adds depth/FocusTrap/Dialog routing and the explicitly approved correction to the
inherited ordering cycle. The [Layer anchor-name helper](docs/layer-anchor-name-port.md)
is used by the existing demand-loaded truncation presentation without changing its
lifecycle. The [corrective-host resolver](docs/layer-host-port.md) now supports
HoverCard's existing mount path with source-owned unsafe/managed/dialog boundaries.
The [framework-only press boundary](docs/layer-click-boundary-port.md) stops HoverCard
presses in the virtual tree without stopping native document/window delivery.
The approved [Dialog follow-up](docs/dialog-layer-boundary-port.md) forwards caller
click callbacks in both modes and adds the modal-only press boundary; inline previews still bubble.
The [Popover operation ledger](docs/popover-operations-port.md) accounts for HoverCard's
native calls without changing reveal scheduling; deferred replay remains a helper prerequisite.
The full context renderer and all eight hook details remain open; this is not a completed port.

Publishing remains disabled until package metadata and licensing are confirmed.
See [third-party notices](THIRD_PARTY_NOTICES.md) for the upstream MIT license.

The [ChatDictationButton examples](docs/chat-dictation-button-port.md) use
`use_metered_chat_dictation` for live speech and microphone levels in composer
send actions. Live browser verification remains open.

## Run the showcase

Requires Rust (edition 2024), Dioxus CLI 0.7, and the WebAssembly target:

```sh
rustup target add wasm32-unknown-unknown
cargo install dioxus-cli --version '~0.7' --locked

dx serve --example showcase --web
```

For the isolated inline Code patterns (not CodeBlock), run
`dx serve --example code_patterns --web --port 8087`.

## Use the library locally

```toml
[dependencies]
astryx-dioxus = { path = "../astryx-dioxus" }
dioxus = { version = "0.7.3", features = ["web"] }
```

```rust
use astryx_dioxus::{Button, STYLES};
use dioxus::prelude::*;

#[component]
fn App() -> Element {
    rsx! {
        document::Style { "{STYLES}" }
        Button { label: "Save", onclick: move |_| println!("clicked") }
    }
}
```

The library does not select a renderer. The showcase uses the web renderer.
CSS styles target HTML/webview output, not a native renderer.

## Layout

- `src/aspect_ratio/`: CSS-only ratio box and fit slot; child semantics and operations stay caller-owned.
- `src/badge/`, `src/button/`, `src/button_group/`, `src/card/`, `src/clickable_card/`, `src/divider/`, `src/icon/`, `src/icon_button/`, `src/kbd/`, `src/progress_bar/`, `src/skeleton/`, `src/spinner/`, `src/status_dot/`: upstream-owned component modules, named using Rust conventions.
- `src/blockquote/`: semantic quote and bare attribution; no layout/typography dependency.
- `src/carousel/`: [Carousel](docs/carousel-port.md), with native scrolling, optional snap, and logical navigation. Optional edge fades indicate overflow. `CarouselWithControls` adds wrap-around navigation and an imperative handle; snap paging remains open.
- `src/overflow_list/`: [Overflow List](docs/overflow-list-port.md), with single-row measurement, a caller-rendered overflow indicator, and opt-in overflow change notifications. Multi-row layout and parent observation remain open.
- `src/toolbar/`: [Toolbar](docs/toolbar-port.md), with named action lanes, roving keyboard focus, and a shared Section divider rail for tabs. The focused showcase includes the Three Slot arrangement and a native-selector adaptation of Table Filter.
- `src/stepper/`: [Stepper and Step](docs/stepper-port.md), with controlled ordered progress, optional navigation, responsive collapse, on-track indicators, and all seven Stepper showcase patterns. Browser and visual verification remain open.
- `src/segmented_control/`: [Segmented Control and Item](docs/segmented-control-port.md), with controlled radio selection, disabled reasons, pointer tracking, and a sliding selection surface. Exact upstream spring physics and browser verification remain open.
- `src/toggle_button/`: [ToggleButton](docs/toggle-button-port.md) supports optimistic async actions and icon-only label tooltips. [ToggleButtonGroup](docs/toggle-button-group-port.md) owns controlled single and multiple selection; group touch tracking remains pending.
- `src/selectable_card/`: controlled Card selection and its private native input context; not a completed Lab group migration.
- `src/stack/`: Stack and its axis/wrap types, plus StackItem.
- `src/h_stack/`: [HStack](docs/h-stack-port.md), the horizontal Stack wrapper with both original patterns.
- `src/v_stack/`: [VStack](docs/v-stack-port.md), the vertical Stack wrapper with both original patterns.
- `src/avatar/`: [Avatar](docs/avatar-port.md) and [AvatarStatusDot](docs/avatar-status-dot-port.md), with offline image examples and status-name composition.
- `src/avatar_group/`: [AvatarGroup](docs/avatar-group-port.md) and [AvatarGroupOverflow](docs/avatar-group-overflow-port.md), with shared member geometry and keyboard navigation.
- `src/table/`: [TableHeader](docs/table-header-port.md), [TableBody](docs/table-body-port.md), and [TableFooter](docs/table-footer-port.md), unstyled native table sections, plus native [TableCell](docs/table-cell-port.md), [TableHeaderCell](docs/table-header-cell-port.md), and [TableRow](docs/table-row-port.md). [Table](docs/table-port.md) now composes these parts in children mode. [TableSelectionToolbar](docs/table-selection-toolbar-port.md) presents caller-owned bulk actions and selection summaries. Data mode supports column-generated headers and optional controlled [Table filtering](docs/use-table-filtering-port.md) with popover, inline, and compact-inline controls. Supported editor kinds and remaining source/appearance gates are documented separately; this is not a completed Table migration.
- `src/mobile_nav/`, `src/app_shell/`: [MobileNav](docs/mobile-nav-port.md), [MobileNavToggle](docs/mobile-nav-toggle-port.md), and their caller-controlled mobile state provider. [AppShell](docs/app-shell-port.md) composes the desktop and responsive layouts, including automatic, configured, and caller-owned drawers. Browser parity and Theme-defined breakpoints remain open.
- `src/side_nav/`: [SideNav](docs/side-nav-port.md) in expanded mode, [SideNavHeading](docs/side-nav-heading-port.md) and [SideNavSection](docs/side-nav-section-port.md), with static and linked headings and named groups. [SideNavCollapseButton](docs/side-nav-collapse-button-port.md) supports caller-controlled collapse. [SideNavItem](docs/side-nav-item-port.md) supports expanded-rail leaf links and actions. Rail context and menu integration remain pending.
- `src/outline/`: [Outline](docs/outline-port.md), a table of contents with native fragment links and a sliding current-location marker at both densities. The current location follows the nearest scroll scope or a caller-supplied active ID. Managed navigation and explicit scroll scoping remain open.
- `src/pagination/`: [Pagination](docs/pagination-port.md) retains the controlled Pages and Compact API. `PaginationWithOptions` adds all six displays, cursor and item-count modes, page-size selection, link routing, and async page changes. The showcase includes all four named patterns; browser parity remains open.
- `src/tab_list/`: [Tab](docs/tab-port.md), and [TabList](docs/tab-list-port.md), with controlled selection, navigation or panel semantics, arrow-key focus, and horizontal overflow fades. [TabMenu](docs/tab-menu-port.md) adds a keyboard-navigable picker in navigation mode; panel-mode integration remains open.
- `src/nav_icon/`: [NavIcon](docs/nav-icon-port.md), a circular accent mark with caller-owned artwork and semantics. Both pinned arrangements use offline Neutral glyphs; live verification and the PageNavHeader scope decision remain open.
- `src/top_nav/`: [TopNav](docs/top-nav-port.md) in default mode with all seven named showcase patterns, [TopNavHeading](docs/top-nav-heading-port.md), [TopNavItem](docs/top-nav-item-port.md), [TopNavMegaMenuFeaturedCard](docs/top-nav-featured-card-port.md), and [TopNavMegaMenuItem](docs/top-nav-mega-menu-item-port.md). [TopNavMegaMenu](docs/top-nav-mega-menu-port.md) adds delayed desktop hover and an inline drawer disclosure via the TopNav render-mode provider. [TopNavMenu](docs/top-nav-menu-port.md) adds a compact keyboard-navigable popup with hover and sibling switching inside TopNav; further upstream hover parity and drawer integration remain pending.
- `src/input_group/`: [InputGroup](docs/input-group-port.md) and [InputGroupText](docs/input-group-text-port.md), with named rows and logical addon styling. Production input integration remains pending.
- `src/citation/`: [Citation](docs/citation-port.md), with inline source labels and superscript references.
- `src/chat/`: [ChatSystemMessage](docs/chat-system-message-port.md) for transcript notices and [ChatSendButton](docs/chat-send-button-port.md) for standalone send/stop actions. [ChatMessageMetadata](docs/chat-message-metadata-port.md) adds timestamp, footer, and delivery status slots. [ChatMessage](docs/chat-message-port.md) supplies named articles and sender context. [ChatMessageBubble](docs/chat-message-bubble-port.md) adds filled and ghost surfaces. [ChatMessageList](docs/chat-message-list-port.md) provides a focusable transcript log. [ChatLayoutScrollButton](docs/chat-layout-scroll-button-port.md) adds a caller-controlled scroll action. [ChatLayout](docs/chat-layout-port.md) supports internal, parent, and document scrolling with a bottom composer dock. [ChatDictationButton](docs/chat-dictation-button-port.md) displays caller-owned listening state. [ChatTokenizedText](docs/chat-tokenized-text-port.md) renders inline token replacements. [ChatComposerTokenElement](docs/chat-composer-token-element-port.md) renders noneditable inline composer tokens. [ChatToolCalls](docs/chat-tool-calls-port.md) displays tool status and expandable results. [ChatComposerDrawer](docs/chat-composer-drawer-port.md) adds inline disclosure for supplementary composer content. [ChatComposerInput](docs/chat-composer-input-port.md) adds native draft entry, history, keyboard submission, attachments, and speech recognition examples. [ChatComposer](docs/chat-composer-port.md) connects the input and Send/Stop actions with a shared draft. List-to-message density now inherits on omission, with explicit message overrides. Composer token integration and full older-message-loading acceptance remain pending.
- `src/toast/`: [Toast](docs/toast-port.md), with an inline preview, an imperative queue through `ToastViewport` or `LayerProvider`, and seven source-derived examples. Renderer-free fallback mounting and interactive modal rehosting remain open.
- `src/hover_card/`: [Hover Card](docs/hover-card-port.md), with supplementary previews on hover, focus, and eligible taps. `HoverCardWithOptions` adds trigger and visibility policies; `use_hover_card` binds a caller-rendered trigger. Browser verification, fullstack hydration, and shared Escape routing remain open.
- `src/layer/`: `use_layer` supplies typed context and fixed layers, retained marker-based hosting, optional lazy mounting, logical CSS anchoring, viewport gutters, browser-dismissal reconciliation, and software-keyboard clearance. `examples/use_layer.rs` demonstrates retained, lazy, and fixed surfaces. [LayerProvider](docs/layer-provider-port.md) supplies inherited viewport insets and the root Toast host.
- `src/popover/`: [Popover](docs/popover-port.md), with anchored dialog or caller-owned semantics, logical alignment, and explicit, automatic, or sibling triggers. Shared layer stacking and adaptive sheet presentation remain open.
- `src/dialog/`: [Dialog](docs/dialog-port.md) and [DialogHeader](docs/dialog-header-port.md), with native modal dismissal and title focus. The additive [imperative hook core](docs/use-imperative-dialog-port.md) covers lifecycle/options and a functional showcase; [viewport entrance input](docs/layer-entrance-input-port.md) is a partial Layer-owned prerequisite. [Named Layer text/structure resets](docs/layer-resets-port.md) now apply to both Dialog modes. The approved [automatic title-naming core](docs/dialog-naming-port.md) makes `Dialog.label` omission-aware; direct `DialogProps` values now use `Option<String>`. Naming/hydration identity proof, the provider audit, full input-hold/modal hosting and the full source examples remain prerequisites. Nested-modal integration and transitions remain pending.
- `src/alert_dialog/`: [AlertDialog](docs/alert-dialog-port.md), a confirmation dialog with initial Cancel focus and a caller-owned action.
- `src/lightbox/`: [Lightbox](docs/lightbox-port.md), with the original fullscreen image API and a configured viewer for galleries, native video, and image zoom and pan. Browser and device verification remain open.
- `src/bottom_sheet/`: [Bottom Sheet](docs/bottom-sheet-port.md), with modal and nonmodal presentation, drag detents, and standalone stack and replacement flows. Browser and device verification remain open. The [Bottom Sheet Switcher](docs/bottom-sheet-switcher-port.md) remains a compatibility API; prefer standalone sheets for new flows.
- `src/drawer/`: [Drawer](docs/drawer-port.md) and [DrawerHeader](docs/drawer-header-port.md), with controlled modal and non-modal panels, responsive width budgets, and caller-owned close actions. Browser verification and compatibility limits are documented in the port notes.
- `src/nav_menu/`: [NavHeadingMenu](docs/nav-heading-menu-port.md) and [NavHeadingMenuItem](docs/nav-heading-menu-item-port.md), with custom menu rows, disabled-row keyboard navigation, buffered typeahead, shared pointer selection, and overflow-aware touch scrolling. Heading popovers supply dismissal callbacks. Expanded side headings retain their menu on selection. Public props remain unchanged.
- `src/overlay/`: [Overlay](docs/overlay-port.md), with desktop reveal and controlled scrim visibility. Touch and OverlayRegion integration remain pending.
- `src/power_search/`: [Power Search](docs/power-search-port.md), with a backward-compatible filter form, configured token field, typed local editors, staged bottom-sheet workflow, and controlled/preset/full-featured/table recipes. The additive [typed configuration hook](docs/use-power-search-config-port.md) now powers the Directory without replacing legacy helpers. Full date/time/entity/item-list editor, async-source and presentation parity remain open.
- `src/tokenizer/`: [Tokenizer](docs/tokenizer-port.md), with local search and removable tokens. Async sources and touch-sheet presentation remain open.
- `src/typeahead/`: [TypeaheadItem](docs/typeahead-item-port.md), the standalone result presentation, and [BaseTypeahead](docs/base-typeahead-port.md), a local-search combobox. [Typeahead](docs/typeahead-port.md) adds Field and InputGroup integration; `TypeaheadWithOptions` supports incremental sources, custom results, and listbox or dialog menus. Browser verification and Layer anchoring remain open.
- `src/command_palette/`: [CommandPaletteEmpty](docs/command-palette-empty-port.md), [CommandPaletteGroup](docs/command-palette-group-port.md), [CommandPaletteInput](docs/command-palette-input-port.md), [CommandPaletteFooter](docs/command-palette-footer-port.md), [CommandPaletteList](docs/command-palette-list-port.md), and [CommandPaletteItem](docs/command-palette-item-port.md), with standalone result surfaces and keyboard guidance. Item now has omission-aware palette state and both named Basic/inline Text–Kbd recipes; its six bounded details are verified, not full parent completion. [Command Palette](docs/command-palette-port.md) integrates local search and keyboard selection; async sources and shortcut integration remain open.
- `src/breadcrumbs/`: [Breadcrumbs](docs/breadcrumbs-port.md) and [BreadcrumbItem](docs/breadcrumb-item-port.md), with named navigation trails and link, button, and current-page forms. Menu integration remains pending.
- `src/token/`: [Token](docs/token-port.md), with static, clickable, and link forms and optional removal.
- `src/complex_selector/`: [Complex Selector](docs/complex-selector-port.md), with typed controlled values, optimistic async changes, custom triggers, and an internally managed dialog. The showcase includes the fruit grid, staged deadline picker, and searchable destination tree; browser and visual verification remain open.
- `src/multi_selector/`: [Multi Selector](docs/multi-selector-port.md), with controlled selection in a native listbox. The custom popup and rich options remain open.
- `src/selector/`: [SelectorOption](docs/selector-option-port.md), a presentational Item row. [Selector](docs/selector-port.md) retains the native single-choice API; `SelectorWithOptions` adds controlled rich options, search, and popover/sheet presentation. The standalone combobox hook and browser verification remain open.
- `src/item/`: [Item](docs/item-port.md), with static slot composition, native button/link actions, selected/disabled states, and delegation to a caller-owned nested control. Custom roots, Swipe integration, and independent appearance/accessibility verification remain open.
- `src/tree_list/`: [Tree List](docs/tree-list-port.md), with recursive branches, keyboard navigation, row customization, three densities, both guide variants, and tree-local touch disclosure motion. Shared container animation and browser/visual verification remain open.
- `src/list/`: [List](docs/list-port.md), with ordered and unordered containers, plus [ListItem](docs/list-item-port.md) forwarding static/native action/link rows, selected and disabled states, and nested-control delegation through Item. Swipe, keyed motion, reordering and full source-fidelity gates remain open.
- `src/metadata_list/`: [MetadataList](docs/metadata-list-port.md) and [MetadataListItem](docs/metadata-list-item-port.md), with native description-list pairs, column layouts, and disclosure.
- `src/empty_state/`: [EmptyState](docs/empty-state-port.md), with native headings, compact layout, and shared rendered-text announcements.
- `src/timer/`: [Timer](docs/timer-port.md), with elapsed and clock formats and browser-driven duration updates.
- `src/code_block/`: [Code Block](docs/code-block-port.md), with plain source, unified diff rows, a line gutter, and copy feedback. `CodeBlockWithLanguage` adds built-in highlighting. `CodeBlockWithOptions` adds opt-in languages, syntax themes, highlight modes, and copy callbacks without changing the existing props structs.
- `src/markdown/`: [Markdown](docs/markdown-port.md) renders a subset of the pinned syntax as Dioxus nodes without raw HTML, including GFM data tables that reuse Table's horizontal viewport. Citations, extensions, and streaming remain open.
- `src/rich_text/`: [RichTextView](docs/rich-text-view-port.md), with read-only rendering of persisted Lexical state for the default nodes and an invalid-input fallback.
- `src/timestamp/`: [Timestamp](docs/timestamp-port.md) keeps the existing UTC API; `TimestampWithOptions` adds ISO input, browser-localized and relative formats, typography, and copyable detail cards. Native IANA-zone formatting and provider calendars remain open.
- `src/thumbnail/`: [Thumbnail](docs/thumbnail-port.md), with attachment preview states and separate Open and Remove actions.
- `src/form_layout/`: [FormLayout](docs/form-layout-port.md), with responsive field arrangement, layer-scoped defaults, and five source-derived examples using existing controls. Entry-error policy and input-family optionality integration remain incomplete.
- `src/date_range_input/`: [Date Range Input](docs/date-range-input-port.md), with two native endpoints and inclusive range validation. Calendar and preset integration remain open.
- `src/date_time_input/`: [Date and Time Input](docs/date-time-input-port.md), with separate native pickers, commit-time constraints, and optimistic async changes to one combined ISO value. Adaptive and custom pickers remain open.
- `src/calendar/`: [Calendar](docs/calendar-port.md), with a Gregorian month grid, single-date selection, and inclusive bounds. Range selection and localization remain open.
- `src/date_input/`: [Date Input](docs/date-input-port.md), with controlled Gregorian typed entry, native/adaptive pickers, entry validation, and optimistic actions. Locale/calendar parity and shared Calendar customization remain open.
- `src/time_input/`: [Time Input](docs/time-input-port.md), with typed and adaptive native entry, locale hour cycles, and draft validation. Bottom-sheet wheels and browser verification remain open.
- `src/number_input/`: [Number Input](docs/number-input-port.md), with commit-only numeric drafts, locale-aware parsing, clamping, and retained rejections. The existing props surface still lacks formatting, custom steppers, and other upstream options.
- `src/file_input/`: [File Input](docs/file-input-port.md), with a native picker and form behavior. Dropzone and controlled selection remain open.
- `src/field/`: [Field](docs/field-port.md) and [FieldLabel](docs/field-label-port.md), with native label and group-label forms and attached or detached status. Plain-text label help uses InfoTip; tooltip-only status remains pending.
- `src/collapsible/`: [Collapsible](docs/collapsible-port.md), and [CollapsibleGroup](docs/collapsible-group-port.md), with disclosure focus return and single or multiple selection. The group showcase includes a Card-per-item accordion and a divided density comparison. Group chevron defaults and Collapsible layout animation remain open.
- `src/text_area/`: [TextArea](docs/text-area-port.md), a controlled native multiline field with optional keyboard hints and a native UTF-16 limit. The separate grapheme counter and async state remain open.
- `src/text_input/`: [TextInput](docs/text-input-port.md), a controlled native single-line field. Includes an opt-in [clear action](docs/input-clear-button-port.md). InputGroup integration remains open.
- `src/checkbox_input/`: [CheckboxInput](docs/checkbox-input-port.md), a controlled native checkbox with mixed state, a decorative indicator, and detached validation status.
- `src/banner/`: [Banner](docs/banner-port.md), with status messages, actions, dismissal focus restoration, and supplementary disclosure. The showcase includes caller-announced async save outcomes; browser and visual verification remain open.
- `src/slider/`: [Slider](docs/slider-port.md), a controlled native single-thumb range input. Dual-thumb range and custom presentation remain open.
- `src/switch/`: [Switch](docs/switch-port.md), a controlled native on/off switch with optimistic async actions, disabled-reason help, and touch dragging. Focused Chrome interaction/contrast/touch suites passed; independent reference appearance, device, speech and parent checks remain open.
- `src/checkbox_list/`: [CheckboxList](docs/checkbox-list-port.md) and [CheckboxListItem](docs/checkbox-list-item-port.md), a named group and individually controlled checkbox rows. Collection mode remains open.
- `src/radio_list/`: [RadioList](docs/radio-list-port.md), a named group for caller-owned radios or controlled [RadioListItem](docs/radio-list-item-port.md) rows. Row-surface clicks delegate to the native radio; focusable disabled options and disabled-reason help remain open.
- `src/field_status/`: [FieldStatus](docs/field-status-port.md), with attached and detached validation messages and shared live announcements. Field control integration remains pending.
- `src/context_menu/`: [Context Menu](docs/context-menu-port.md), with a desktop popup for existing menu rows. Touch and submenu integration remain open.
- `src/more_menu/`: [More Menu](docs/more-menu-port.md), an icon-only trigger that delegates menu behavior to Dropdown Menu.
- `src/dropdown_menu/`: [Dropdown Menu](docs/dropdown-menu-port.md) provides data and compound menus with anchored flyouts, controlled visibility, custom triggers, and adaptive sheets with drill-in. [DropdownMenuDivider](docs/dropdown-menu-divider-port.md), [DropdownMenuGroup](docs/dropdown-menu-group-port.md) (also [ContextMenuGroup](docs/context-menu-group-port.md)), [DropdownMenuRadioGroup](docs/dropdown-menu-radio-group-port.md), [DropdownMenuRadioItem](docs/dropdown-menu-radio-item-port.md), [DropdownMenuCheckboxItem](docs/dropdown-menu-checkbox-item-port.md) (also [ContextMenuCheckboxItem](docs/context-menu-checkbox-item-port.md)), and [DropdownMenuItem action and destination rows](docs/dropdown-menu-item-port.md), also exported as [ContextMenuItem](docs/context-menu-item-port.md). [Dropdown Menu Submenu](docs/dropdown-sub-menu-port.md) supplies the compound submenu rows. The Dropdown Menu follow-up is source-compared but its browser and visual checks remain open.
- `src/scrollable_area/`: [ScrollableArea](docs/scrollable-area-port.md), with a native viewport, logical scroll axes, and overflow-dependent keyboard access.
- `src/layout/`: [Layout](docs/layout-port.md), [LayoutContent](docs/layout-content-port.md), LayoutHeader, LayoutFooter, [LayoutPanel](docs/layout-panel-port.md), and shared padding helpers. Panel resize integration remains pending.
- `src/layer/`: LayerContentBoundary resets surface contexts. [Entrance-only input holds](docs/layer-entrance-input-port.md), shared utilities, and [named text/structure styles](docs/layer-resets-port.md) remain with their source owners. The public layer hook does not imply completion of Popover, Tooltip, or the remaining dependent components.
- `src/size_context/`: Astryx's shared size context/provider.
- `src/link/`: Link, [LinkProvider](docs/link-provider-port.md), shared renderer types, target/rel handling, and linkification. Providers support nearest-scope inheritance, explicit control overrides, live renderer changes and native-anchor resets through `LinkComponent::Native`. Built-in link controls check both destinations before router handoff and omit router-only metadata from native roots. `LinkRouterDestinationValue` retains application-owned route objects through the existing `to` attribute channel; `href` remains the canonical native URL. The Link Provider showcase includes nested/native scopes, typed routes and a caller-owned navigation action.
- `src/text/`, `src/theme/`: Text typography and truncation support, upstream-owned type definitions, [MediaTheme](docs/media-theme-port.md), and [SyntaxTheme](docs/syntax-theme-port.md) for scoped syntax palettes. [Theme](docs/theme-port.md) provides stylesheet-backed scopes; root and portal synchronization remain open.
- `src/hooks/`, `src/tooltip/`: shared press/tooltip renderer bridges under their source owners, plus [Tooltip’s inline-text path](docs/tooltip-inline-port.md), [hook identity/render options and visible-hold announcements](docs/use-tooltip-port.md), [development warnings](docs/use-dev-warning-port.md), [merged refs](docs/use-merged-refs-port.md), and the standalone [single-row overflow hook](docs/use-overflow-port.md). Hook and utility owners remain separate; documented subset, hydration, source appearance and actual-speech gates remain open.
- `src/hooks/use_container_reveal.rs`: [useContainerReveal](docs/use-container-reveal-port.md), a CSS-only scoped hover/focus reveal hook with live options, nested isolation, dwell timing and the pinned three-file row-actions recipe. Six detail requirements are verified and published in PR #504; full-parent gates remain open. The isolated fixture runs with `dx serve --example container_reveal --web`.
- `src/icon/use_icon.rs`: [useIcon](docs/use-icon-port.md), raw semantic/namespaced artwork with provider and explicitly registered document-root lookup, shared observer cleanup and the actual Status Row recipe. Five bounded details were verified and published in PR #510; full Theme/Icon gates stay open. Run `dx serve --example use_icon --web` for isolated lifecycle diagnostics.
- `src/table/plugins/row_status/`: [useTableRowStatus](docs/use-table-row-status-port.md), exclusive semantic/custom markers with stable caller getters, shared named paints and provider-local semantic factories. Seven bounded details were verified and published in PR #508. The existing `Table.row_status` adapter and full-parent limits remain. The isolated fixture is `dx serve --example table_row_status --web`.
- `src/table/plugins/pagination/`: [useTablePagination](docs/use-table-pagination-port.md), controlled Table plugin controls with live display/placement/alignment, localized dual landmarks and caller-owned rows. The optional `TablePlugins.pagination` field is an explicitly approved exhaustive-literal break. Seven detail requirements were verified and published in PR #506; full-parent gates remain open. Run `dx serve --example table_pagination --web` for the dedicated fixture.
- `src/table/plugins/sticky_columns/`: [useTableStickyColumns](docs/use-table-sticky-columns-port.md), with verified contiguous runs, logical offsets, shared-token seams and observer cleanup. Four detail requirements are verified and published in PR #500. Full-migration parent gates remain open.
- `src/hooks/use_indicator_focus_ring.rs`: [useIndicatorFocusRing](docs/use-indicator-focus-ring-port.md), with caller-owned refs, shared-token outlines on the indicator, native focus-visible gating and cleanup. Four detail requirements are verified and published in PR #498. Full-migration parent gates remain open.
- `src/info_tip/`: [InfoTip](docs/info-tip-port.md), a native button that previews and pins plain-text help.
- `src/animator/`: [source-owned factory runtime](docs/animator-factory-runtime.md), with the original framework-independent factory and native playing-card recipe. The additive [public Rust factory/handle](docs/rust-animator-api.md) supplies caller-owned DOM attachment, eager completion futures, synchronous snapshots and explicit cleanup without new dependencies. The hook, independent original appearance and full parent acceptance remain open.
- `src/motion/`: [pinned private motion foundation](docs/shared-motion-foundation.md), including analytic dynamics, compositor tracks, presentation, roles and reduction policy. Library asset retention preserves its one canonical graph for the Rust factory. Component integration and full cross-browser acceptance remain open; this is not a public Motion migration.
- `src/visually_hidden/`: [VisuallyHidden](docs/visually-hidden-port.md), with fixed clipping, custom roots, and the four original patterns.
- `src/interactive_role_context/`, `src/utils/`: inherited role, shared navigation policy, text-direction and platform-detection adapters; no combined control environment.
- `src/i18n/`: the server-safe strong-RTL predicate and [InternationalizationProvider](docs/internationalization-provider-port.md) for scoped plain-text catalogs, plus the public [locale accessor](docs/use-locale-port.md). Existing consumer fallback behavior is preserved. Rich catalogs, direction and calendar context remain open.
- `src/input_group/`: the input-owned internal state contract used by existing controls; not a completed InputGroup component.
- `src/compatibility/`: adapters for provisional public APIs only. Core components resolve independent upstream-owned contexts instead of a combined Button environment.
- `src/lib.rs`: selected public re-exports; existing root imports remain available.
- `assets/styles/`: editable theme, shared, and component styles. [`order.txt`](assets/styles/order.txt) preserves cascade order; locate existing rules here before adding new ones.
- `assets/astryx.css`: generated public bundle embedded by `astryx_dioxus::STYLES`. After editing a source stylesheet, run `python3 scripts/bundle_styles.py` and commit the updated bundle. Cargo builds do not require Python.
- `examples/showcase.rs`: interactive web showcase.
- `tests/`: server-rendered component tests.

## Checks

```sh
python3 scripts/bundle_styles.py --check
python3 scripts/check_rust_runtime.py
cargo fmt --check
cargo check --locked --lib --no-default-features
cargo check --locked --lib --no-default-features --target wasm32-unknown-unknown
cargo clippy --locked --lib --no-default-features --target wasm32-unknown-unknown -- -D warnings
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo check --locked --example showcase --target wasm32-unknown-unknown
```

### Internal motion probes

Default component builds keep motion internals private. The optional `motion-internals` feature exposes hidden, unstable namespaces for repository probes. It also includes retained reference math, registry inspection, and typed custom animation channels. These are not supported application APIs.

The motion and factory probes link the library instead of recompiling private source trees. Enable the feature for `motion_contract_probe`, `motion_foundation`, and `create_animator`:

```sh
dx build --locked --web --features motion-internals --example motion_contract_probe
dx build --locked --web --release --features motion-internals --example motion_contract_probe
dx serve --locked --web --features motion-internals --example motion_foundation
cargo clippy --locked --features motion-internals --example motion_contract_probe --example motion_foundation --example create_animator --target wasm32-unknown-unknown -- -D warnings
```

CI retains the default checks above. It also builds and checks the probe configuration and runs every existing motion and factory contract assertion. Browser assertions and numeric tolerances remain unchanged.

AspectRatio's offline suite: `python3 /tmp/astryx-interactive-cards-reference/browser_lock.py node tests/aspect_ratio.browser.mjs`
against its own `aspect_ratio` example on port 8092; provenance-only check:
`node tests/aspect_ratio_source.mjs`. See [verification boundaries](docs/aspect-ratio-port.md).

For browser interaction checks, see [Button browser testing](docs/button-port.md#browser-checks),
[ButtonGroup testing](docs/button-group-port.md#verification),
[IconButton testing](docs/icon-button-port.md#verification), [Link testing](docs/link-port.md#verification),
[Spinner testing](docs/spinner-port.md#examples-and-verification), [Badge testing](docs/badge-port.md#verification),
[Divider testing](docs/divider-port.md#verification), [Kbd testing](docs/kbd-port.md#verification),
[Skeleton testing](docs/skeleton-port.md#verification), [StatusDot testing](docs/status-dot-port.md#verification),
[ProgressBar testing](docs/progress-bar-port.md#verification), [Card testing](docs/card-port.md#verification),
[ClickableCard testing](docs/clickable-card-port.md#verification),
and [SelectableCard testing](docs/selectable-card-port.md#verification-and-integration-boundary).
Blockquote's offline suite is `node tests/blockquote.browser.mjs` (preview port 8091),
with `node tests/blockquote_source.mjs` and `node tests/blockquote.contrast.mjs`;
see its verification notes. For Stack, serve `dx serve --example stack --web --port 8093` and run
`python3 /tmp/astryx-interactive-cards-reference/browser_lock.py node tests/stack.browser.mjs`;
`python3 tests/stack_source.py --check` verifies the offline source-derived fixture.
Run `python3 /tmp/astryx-interactive-cards-reference/browser_lock.py node tests/stack_published.browser.mjs`
for the older frozen published-pattern layout comparison on the same owned 8093 preview.
For actual rendered patterns, serve the focused `stack` example on owned port 8097, then run
`STACK_URL=http://127.0.0.1:8097 python3 /tmp/astryx-interactive-cards-reference/browser_lock.py node tests/stack_patterns.browser.mjs`,
`python3 /tmp/astryx-interactive-cards-reference/browser_lock.py node tests/stack_raster.browser.mjs`,
and `python3 tests/stack_raster.py`. These write additive corrected/control fixtures;
the historical actual/published captures remain intact. None needs catalog access.
`tests/stack_published.capture.mjs` is a separate opt-in network capture, also requiring the lock.
See its verification notes for the cache input, evidence limits and remaining gaps.
Run all fourteen existing component suites: `node tests/button.browser.mjs`, `node tests/button_group.browser.mjs`,
`node tests/icon_button.browser.mjs`, `node tests/link.browser.mjs`, `node tests/spinner.browser.mjs`,
`node tests/badge.browser.mjs`, `node tests/divider.browser.mjs`, `node tests/kbd.browser.mjs`,
`node tests/skeleton.browser.mjs`, `node tests/status_dot.browser.mjs`, `node tests/progress_bar.browser.mjs`,
`node tests/card.browser.mjs`, `node tests/clickable_card.browser.mjs`, and `node tests/selectable_card.browser.mjs`.
Also run `node tests/container_press.browser.mjs` for the shared card press profile.
The internal `tests/native_event_boundary.browser.mjs` proof requires serving the
`native_event_boundary` example separately. ClickableCard's contrast audit
(`node tests/clickable_card.contrast.mjs`) intentionally exits 1 for preserved
conditional active-text and focus findings; see its verification notes.
SelectableCard's additional suites are `node tests/selectable_card_events.browser.mjs`,
`node tests/selectable_card_press.browser.mjs` and `node tests/selectable_card_layer.browser.mjs`.
Serve the `interactive_card_boundaries` example on port 8083 for
`node tests/interactive_card_boundaries.browser.mjs` and
`node tests/selectable_card_forced_colors.browser.mjs` (or set `INTERACTIVE_CARD_BOUNDARIES_URL`).
Serialize CDP sessions using the shared browser lock. SelectableCard's contrast audit
(`node tests/selectable_card.contrast.mjs`) intentionally exits 1 for 218/468
conditional persistent-ring findings. The approved forced-color cue and its final
integrated proof are recorded separately in its verification notes.
Card's contrast audit (`node tests/card.contrast.mjs`) intentionally exits 1 for
4/336 inherited core secondary-text findings; decorative edges get no invented graphic threshold.
Also run `node tests/progress_bar_motion.browser.mjs` for native timing/resize/media/cleanup contracts.
ProgressBar's contrast audit (`node tests/progress_bar.contrast.mjs`) intentionally exits 1:
approved track/fill boundaries pass all modeled cases, but 15/168 conditional disabled-marker
findings retain the source ink palette.
Also run `node tests/status_dot_tooltip.browser.mjs` for native placement/pin/name/hit-area ownership.
StatusDot's contrast audit (`node tests/status_dot.contrast.mjs`) intentionally exits 1:
resting cases pass, but the preserved pulse minimum has 33/60 conditional essential-plate
and 33/60 optional-glyph findings below 3:1. Approved neutral custom fallback and
universal forced-color outlines resolve separate source gaps; they do not certify color-only status.
Skeleton is decorative and hidden by default; caller-owned regions supply busy semantics.
Its pulse and forced-color visibility are verified without inventing an essential-edge contrast requirement.
Kbd's audit (`node tests/kbd.contrast.mjs`) passes its 12 modeled keycap-text cases;
Kbd displays shortcuts but never registers them. Its localized text is caller-supplied.
Divider's audit (`node tests/divider.contrast.mjs`) intentionally exits 1 for
16/16 conditional essential-line findings; secondary labels pass all 16 cases.
Unmatched custom Divider variants retain the documented upstream paint gap.
Standalone Badge's audit (`node tests/badge.contrast.mjs`) passes its 112 modeled
page/surface cases; it does not replace the prior Badge-inside-Button findings.
Also run `node tests/spinner_rotor.browser.mjs` and `node tests/announcement.browser.mjs`
for deterministic renderer-boundary contracts. Spinner's contrast audit
(`node tests/spinner.contrast.mjs`) intentionally exits 1 for unchanged arc/track
and on-media string-label findings; see its verification notes.
The Link audit `node tests/link.contrast.mjs` reports 19/96 active text failures
and intentionally exits 1; merely using the disabled color does not disable a link.
The non-text audit `node tests/icon_button.contrast.mjs` reports conditional
boundary findings and intentionally exits 1; all modeled essential glyph/arc
and focus/backdrop cases meet 3:1.
The Group audit `node tests/button_group.contrast.mjs` also reports unchanged
source-palette failures and intentionally exits 1.
The separate [core-palette contrast audit](docs/button-port.md#core-palette-contrast-conflict)
reports inherited upstream failures under an accepted source-fidelity exception;
run `node tests/button.contrast.mjs` (it exits 1). Those failures are not a claim
of passing contrast or accessibility compliance.

## Migration workflow

1. Inventory the original components, dependencies, states, and design tokens.
2. Port shared tokens before matching component styles.
3. Add each component in its own module and export it from `src/lib.rs`.
4. Preserve semantic HTML, keyboard interaction, and accessible names.
5. Add rendering tests and showcase examples for its states.
6. Compare appearance and behavior with the original before marking it migrated.

Start with Button, then primitives such as inputs, labels, badges, and cards.
Leave complex focus management (dialogs, menus, popovers) until primitives are stable.

### Agent queues in Pi-Bolt

Use [Pi Agent Queues](https://github.com/yuenshingyan/pi-agent-queues) with
version 2 plan support. For a local checkout with that support, run
`pi-bolt install /path/to/pi-agent-queues`. Run `/reload` in an existing session
before using `/queue-run`, `/queue-status`, or `/queue-stop`.

The [queue settings](.pi/agent-queues.json) allow two concurrent checks in
separate worktrees and batch up to two ready contributions per check. Each
contribution must still have focused test coverage. Only one verified batch
updates the task branch at a time.
Each agent owns a
file under [`.pi/agent-queues/`](.pi/agent-queues/). The plans assign every open
checklist entry and requirement. Regenerate and check coverage after changes:

```sh
python3 -B scripts/build_astryx_queues.py
python3 -B scripts/build_astryx_queues.py --check
```

The runner dispatches disjoint file scopes in parallel. It waits to dispatch
an overlapping scope until the previous assignment releases it. The integration
worktree regenerates `assets/astryx.css` after combining stylesheet changes.
Workers add focused regression tests for changed behavior. Before integration,
`python3 scripts/verify_queue_contribution.py` selects suites from the staged
changes and runs focused Rust tests and browser tests in the integration
worktree. A JS or component CSS change needs a browser suite. Use `--list` to
preview the selection without running tests. Browser checks require `dx`, Node,
and Chrome. Set `CHROME_BIN` if Chrome is not in its standard location. The
verifier starts its own headless Chrome after the first preview is ready and
reuses it for that run's browser suites. Each run has a temporary Chrome profile
and a Chrome-assigned loopback CDP port, so concurrent checks need no shared
browser lock. The verifier reads `DevToolsActivePort` from the profile, passes the
endpoint as `CDP_URL`, and stops only processes it starts. When running Chrome
suites manually, set `CDP_URL` to use a custom endpoint; otherwise they default
to `http://127.0.0.1:9222`.
`stack_published` and `tooltip_safari` remain manual-only suites.
Workers report verification-only requirements and blockers without closing the
checklist. The runner records outcomes only in the assigned agent's file. A
new run skips recorded results and holds. Review saved work and any remaining
requirements before clearing a result.

The [old task index](.pi/astryx-batches.json) supplies historical agent ownership
to the generator. The runner does not read it.
