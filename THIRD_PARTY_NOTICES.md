# Third-party notices

## Neutral Lucide icon catalog

`src/themes/neutral/icons.rs` ports the 29 mappings from Meta Astryx's
`packages/themes/neutral/src/icons.tsx` at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
Artwork is from the pinned `lucide-react` 1.67.0 package, without a runtime dependency.
Copyright (c) 2026 Lucide Icons and Contributors; Feather-derived artwork is
Copyright (c) 2013-present Cole Bemis. The complete unchanged ISC and Feather MIT
notices are in [`tests/fixtures/neutral-icons/LICENSE`](tests/fixtures/neutral-icons/LICENSE).
Exact package/node hashes and aliases are recorded in the adjacent `source.json`.

## Meta Astryx

The implementations under `src/toast/`, `src/avatar/`, `src/token/`, `src/stack_item/`, `src/aspect_ratio/`, `src/blockquote/`, `src/badge/`, `src/button/`, `src/button_group/`, `src/card/`, `src/clickable_card/`, `src/selectable_card/`, `src/private_attributes/`, `src/layout/`, `src/divider/`, `src/icon/`, `src/icon_button/`, `src/progress_bar/`, `src/motion/`, `src/visually_hidden/`, `src/skeleton/`, `src/spinner/`, `src/status_dot/`, `src/size_context/`, `src/input_group/`, `src/kbd/`, `src/layer/`, `src/link/`, `src/text/`, `src/theme/`, `src/hooks/`, `src/tooltip/`, `src/interactive_role_context/`, `src/i18n/`, and `src/utils/`, together with `assets/button-group-controller.js` and `assets/astryx.css` adapt Meta Astryx's Button, Link/Text typography and navigation, Spinner, icon sizing/lookup, grouping/context contracts, tooltip/press behavior, design tokens, and implemented theme values:

- Repository: https://github.com/meta/astryx
- Reference revision: `476a3153417dbf75c565f7df05b0784e94ddd59e`
- Sources: `packages/core/src/Button/Button.tsx`, `packages/core/src/Badge/Badge.tsx` (contrast-audit mappings), `packages/core/src/Spinner/{Spinner.tsx,spinnerRotor.ts}`, `packages/core/src/Icon/IconSize.stylex.ts`, `packages/core/src/Tooltip/useTooltip.tsx`, `packages/core/src/utils/{pressFeedback.ts,pressGesture.ts}`, `packages/core/src/theme/tokens.stylex.ts`, `packages/themes/neutral/src/{neutralTheme.ts,neutralPaletteRefs.generated.ts}`, and `apps/docsite/src/themes/astryxTheme.ts`.
- ButtonGroup additionally follows `packages/core/src/ButtonGroup/{ButtonGroup.tsx,ButtonGroupContext.ts}`, `packages/core/src/hooks/{useListFocus.ts,useGroupPressTracking.ts}`, `packages/core/src/IconButton/IconButton.tsx`, and `packages/core/src/Layer/layerScopedContext.tsx` at the same revision.
- Link additionally follows `packages/core/src/Link/`, `Text/`, `InteractiveRoleContext/`, `hooks/{useInteractiveRole.ts,usePressFeedback.ts}`, `Icon/globalIconRegistry.tsx`, `theme/types.ts`, and `utils/safeUrl.ts` at the pinned revision.
- Spinner's standalone motion and announcement support additionally follows `Spinner/{Spinner.tsx,spinnerRotor.ts}` and `hooks/{useAnnounce.ts,useAnnounceRenderedText.ts}` at the same revision. Shared polite/native-dialog support remains under the hooks owner.
- Badge follows `Badge/{Badge.tsx,index.ts}`, shared color tokens, Neutral's Badge/palette overrides, `utils/textDirection.ts`, and `i18n/firstStrongDirection.ts` at the same revision. The static script-property range table is derived from that original expression and retains its source/engine provenance.
- Divider follows `Divider/{Divider.tsx,index.ts}` and its authoritative specification. Its showcase-only native Card/Section/Stack framing follows those original owners and the shared container-padding protocol; it does not claim those components are migrated.
- Kbd follows `Kbd/Kbd.tsx`, `utils/isApplePlatform.ts`, and the Kbd messages in `packages/core/locales/en.json`. Localized text props adapt the catalog boundary without claiming a completed internationalization provider. Keycaps retain the pinned group-only theme target despite the published catalog's additional key class.
- Skeleton follows `Skeleton/{Skeleton.tsx,index.ts}`, its authoritative specification, shared radius/color/duration tokens and the pre-tempo duration contract. The exact held opacity keyframes retain the source's compositor-friendly linear ramps. Native Card/Stack example framing does not claim independent Card/Layout migrations.
- StatusDot follows `StatusDot/{StatusDot.tsx,index.ts}`, its authoritative specification and shared semantic icon tokens. Neutral fallback for unpainted variants and universal forced-color outlines are explicitly approved source-gap corrections. Spec-led tooltip role/host-name policy stays with StatusDot; shared surfaces/show-hide remain Tooltip-owned, hit-area/watch and ref-counted holder remain separate `utils/{hitArea.ts,touchHitArea.ts}` owners, and announcements consume existing hook support. This does not claim public Tooltip/Theme/announcement migrations complete.
- ProgressBar follows `ProgressBar/{ProgressBar.tsx,ProgressBarTouch.ts,ProgressBarMarkTooltip.tsx}`, its authoritative specification, `VisuallyHidden.tsx`, `motion/{themeTiming.ts,uikit/progressBar.ts,uikit/timing.ts}`, `utils/{sharedResizeObserver.ts,touchQueries.ts}`, and the source percentage-message contract. Approved inset boundaries/custom fallback are documented separately from source paint. Shared timing, geometry and tooltip responsibilities retain their upstream owners; supporting public migrations remain independent.
- The private motion foundation additionally retains the pinned `motion/` runtime import closure, `privateAttributes/reducedMotion.stylex.ts` and `utils/{devWarning,flatTree,nodeType,sharedRealm}.ts`. The complete unchanged TypeScript source fixtures, individual Git-blob/SHA-256 provenance and generated ES-module paths are recorded in `scripts/motion_foundation_sources.json` and `tests/fixtures/motion-foundation/upstream/`; those fixtures carry the same MIT notice below. The existing Dioxus shared-realm namespace and legacy eval timing embedding are preserved. This does not implement the public `animator/createAnimator` wrapper or claim full component/Apple-device acceptance. See `docs/shared-motion-foundation.md`.
- The animator runtime follows `packages/core/src/animator/createAnimator.ts` at the same pin. Its native recipe retains the complete plain-JavaScript `mountDeck` body from `packages/cli/assets/templates/blocks/components/createAnimator/AnimatorPlayingCardsVanilla.tsx`, with Dioxus replacing only the final framework mount. The unchanged inputs and source/test provenance are under `tests/fixtures/animator-factory/` and `scripts/animator_factory_sources.json`, covered by the MIT notice below. Source ownership stays separate from `src/motion/`; see `docs/animator-factory-runtime.md` for deferred crate APIs and acceptance limits.
- Card follows `Card/{Card.tsx,index.ts}`, its authoritative specification and `docs/architecture/container-padding.md`. Shared `utils/types.ts` and `Layout/{padding.stylex.ts,container.stylex.ts,containerCorners.stylex.ts,containerBlockBleed.stylex.ts}` retain their upstream ownership; FR3 corrects the documented applied/published inset mismatch. Its six static examples and inline payout row use source-derived native Heading/Stack/Grid/Layout framing without claiming those public migrations, Toast, ClickableCard or SelectableCard complete.
- SelectableCard follows `SelectableCard/{SelectableCard.tsx,selectableCardInput.ts}`, its specification, shared clickable-container/press/focus/overlay owners, and the three SelectableCard templates under the Card directory. Its source-local before-layer compatibility policy and private input channel retain their upstream ownership; no Lab group migration is claimed.
- ClickableCard follows `ClickableCard/{ClickableCard.tsx,index.ts}`, `hooks/useClickableContainer.ts`, `utils/{disabledInteraction.ts,interactionOverlay.stylex.ts,pressFeedback.ts,pressGesture.ts}`, `motion/themeTiming.ts`, `privateAttributes/layerRoot.stylex.ts`, and `Layer/layerSurfacePress.ts` at the same revision. Native owner scoping and weak layer-anchor metadata are documented Dioxus adaptations; the shared press architecture's every-pointer/nested rules supersede the recorded runtime gap. Its three named patterns remain owned by Card's template directory.
- Heading's checkpoint follows `Heading/Heading.tsx`, `Text/{text.stylex.ts,Heading.doc.mjs}`, its specification and shared theme tokens at the same revision. Its four Heading templates plus `Text/TextHeadingLevels.tsx` are adapted in the showcase and offline source-derived fixture; native Stack/Layout adapters and the shared Tooltip bridge are not completed public migrations. See `docs/heading-port.md` for exact source hashes and fidelity boundaries.
- Text's checkpoint follows `Text/{Text.tsx,text.stylex.ts,useTruncation.ts,TruncationTooltip.tsx}`, its specification, `utils/{sharedResizeObserver.ts,sharedMutationObserver.ts,triggerFocus.ts}`, `Tooltip/{Tooltip.tsx,useTooltip.tsx}` and `Layer/{useLayer.tsx,gestureCounter.ts,useTouchTrigger.ts}` at the same revision. The approved shared lifecycle follow-up retains those owners and the private Text-owned Button cut-label adapter. The Text showcase and offline source-derived fixture adapt the eight Text-only CLI templates and the three hook example paths; the native Table/Stack framing and existing shared Tooltip bridge do not claim completed public migrations. See `docs/text-port.md` for verified blob provenance and unresolved fidelity gaps.
- Private Text/Heading truncation presentation additionally follows `Layer/{layerSlideRules.ts,layerViewportInset.stylex.ts,layerAnimations.stylex.ts,layerHost.ts,layerTextReset.stylex.ts,layerStructureReset.stylex.ts}`, `motion/{reducedMotion.stylex.ts,themeTempo.ts}`, `theme/themeMotion.ts` and `utils/moduleLoader.ts` at the same revision. Separate Dioxus assets implement only the required internal subset; source-derived HTML fixtures are not an executed React/StyleX build.
- Blockquote follows `Blockquote/{Blockquote.tsx,index.ts}`, its component documentation/tests/authoritative specification and Storybook stories at the same pin. Its three templates retain the original quote/author strings, with native demo-only Stack/Grid/GridSpan framing and the existing Card. Verified source evidence in `tests/fixtures/blockquote-upstream/` additionally retains the original MIT notices for shared BaseProps/renderability/merge/theme helpers, tokens, Neutral theme/palette, and Card/Grid/Stack owners. This is a pinned-source comparison, not a verified release or published catalog measurement.
- AspectRatio follows `AspectRatio/{AspectRatio.tsx,index.ts}`, its authoritative specification, documentation, tests and all six templates at the pinned revision. `tests/fixtures/aspect_ratio_source/` retains hash-verified upstream files, including shared BaseProps/merge/theming/tokens and demo framing sources; they remain covered by the MIT notice below. Browser references are source-derived, not published measurements. Its image artwork is a locally authored replacement, not copied catalog assets. Native demo frames do not complete Center/Grid/Layout/Text migrations.
- Stack follows `Stack/{Stack.tsx,stack.stylex.ts,index.ts}`, the authoritative `docs/specs/components/Stack/Stack.spec.md`, shared `Layout/padding.stylex.ts`, `utils/{types.ts,themeProps.ts,mergeProps.ts}`, and `BaseProps.ts` at the same revision. `src/stack/` retains that owner; shared sizing/padding remain with their original owners. `tests/fixtures/stack-source-reference.json` includes 25 hash-verified source/spec/test/doc/template texts with their copyright headers, including inspected HStack/VStack/StackItem boundaries; inclusion is not a claim of those migrations. The three Stack named examples retain their upstream template ownership. Token/Avatar/StackItem private exact-pattern slices derive from `Token/Token.tsx`, `Avatar/Avatar.tsx` and `Stack/{StackItem.tsx,stackItem.stylex.ts}`, not public supporting ports. Named Avatar tooltips reuse the existing Tooltip owner. `tests/fixtures/stack-actual/` separately records actual Rust renders and raster comparisons; `stack-published-interactions.json` records original semantics/interaction observations. Exact Stack templates use no profile images, so no external image asset is bundled. The source-derived fixture claims no release equivalence. Separate `tests/fixtures/stack-published.json` and `stack-published/*.png` preserve observed published original DOM/styles/code and screenshots from astryx.atmeta.com (displayed v0.7.16), with timestamp/resource and image digests; the deployment commit is unknown. These Meta original captures are evidence, not screenshots of the port. See `docs/stack-port.md`.
- HStack and VStack follow their respective `HStack/HStack.tsx` and `VStack/VStack.tsx` sources and Basic and Showcase CLI templates at the same pin. Both delegate layout to Stack. See `docs/h-stack-port.md` and `docs/v-stack-port.md`.
- The public StackItem follows `Stack/{StackItem.tsx,stackItem.stylex.ts}`, `hooks/{StackItemScrollRegion.tsx,useScrollRegionProps.ts}`, and the overflow observation contract in `AppShell/observeMainOverflow.ts` at the same pin. It replaces Stack's former demo-only item wrapper and includes both StackItem CLI templates. See `docs/stack-item-port.md`.
- The standalone Toast follows `Toast/Toast.tsx`, its spec, and the adapted saved-document showcase at the same pin. See `docs/toast-port.md`.
- Stack's private Toast demo follows `Toast/{Toast.tsx,ToastViewport.tsx,useToast.tsx,useToastGesture.ts}` and `theme/{MediaTheme.tsx,onMediaTokens.ts}` at the same pin. `tests/fixtures/stack-toast/source.json` preserves twelve hash-verified originals with copyright headers; `published.json` and three PNGs record separate published observations, not deployment/pin equivalence. Shared announcements remain hook-owned; this private demo does not establish public Toast parity. See `docs/stack-toast-port.md`.
- CheckIndicator follows `Indicator/CheckIndicator.tsx` and its specification at the same pin, with Icon retaining ownership of the glyph root. See `docs/check-indicator-port.md`.
- Avatar follows `Avatar/Avatar.tsx`, its component spec, and the standalone catalog arrangements at the same pin. The offline portraits in `tests/fixtures/avatar/` are pinned catalog assets. See `docs/avatar-port.md`.
- AvatarGroup follows `AvatarGroup/AvatarGroup.tsx`, its component spec, and both showcase templates at the same pin. See `docs/avatar-group-port.md`.
- AvatarGroupOverflow follows `AvatarGroup/AvatarGroupOverflow.tsx`, its component spec, and three catalog templates at the same pin. See `docs/avatar-group-overflow-port.md`.
- AvatarStatusDot follows `Avatar/AvatarStatusDot.tsx` and `Avatar/AvatarSizeContext.ts` at the same pin. See `docs/avatar-status-dot-port.md`.
- RadioListItem follows `RadioList/RadioListItem.tsx` and its spec at the same pin. See `docs/radio-list-item-port.md`.
- CollapsibleGroup follows `Collapsible/CollapsibleGroup.tsx`, its context and spec, and the Single and Multiple Accordion arrangements at the same pin. See `docs/collapsible-group-port.md`.
- Collapsible follows `Collapsible/Collapsible.tsx`, its spec, and the Without Card arrangement at the same pin. See `docs/collapsible-port.md`.
- The LinkProvider showcase adapts `LinkProvider/LinkProviderCustomLink.tsx` at the same pin. See `docs/link-provider-port.md`.
- Banner follows `Banner/Banner.tsx`, its spec, and the adapted Statuses showcase at the same pin. See `docs/banner-port.md`.
- Slider follows the single-thumb path in `Slider/Slider.tsx`, its spec, and the adapted Volume showcase at the same pin. See `docs/slider-port.md`.
- Switch follows `Switch/Switch.tsx`, its spec, and three adapted catalog arrangements at the same pin. See `docs/switch-port.md`.
- The TextInput clear action follows `Field/InputClearButton.tsx` and the Search arrangement at the same pin. See `docs/input-clear-button-port.md`.
- TextInput follows `TextInput/TextInput.tsx`, its spec, and parts of three catalog arrangements at the same pin. See `docs/text-input-port.md`.
- TextArea follows `TextArea/TextArea.tsx`, its spec, and three adapted catalog arrangements at the same pin. See `docs/text-area-port.md`.
- RadioList follows the group layout and field composition in `RadioList/RadioList.tsx`, its spec, and two adapted catalog arrangements at the same pin. See `docs/radio-list-port.md`.
- CheckboxListItem follows the standalone path in `CheckboxList/CheckboxListItem.tsx` and its spec at the same pin. See `docs/checkbox-list-item-port.md`.
- CheckboxList follows the caller-owned rows path in `CheckboxList/CheckboxList.tsx`, its spec, and the adapted notification-preferences arrangement at the same pin. See `docs/checkbox-list-port.md`.
- CheckboxInput follows `CheckboxInput/CheckboxInput.tsx`, its spec, and four adapted catalog arrangements at the same pin. See `docs/checkbox-input-port.md`.
- CheckboxIndicator follows `Indicator/CheckboxIndicator.tsx` and the Indicator family contract at the same pin. See `docs/checkbox-indicator-port.md`.
- RadioIndicator follows `Indicator/RadioIndicator.tsx` and `Indicator/indicator.markers.stylex.ts` at the same pin. See `docs/radio-indicator-port.md`.
- VisuallyHidden follows `VisuallyHidden/VisuallyHidden.tsx`, its specification, and all four original templates at the same pin. See `docs/visually-hidden-port.md`.
- Breadcrumbs follows `Breadcrumbs/Breadcrumbs.tsx`, its component spec, and the five non-menu catalog arrangements at the same pin. See `docs/breadcrumbs-port.md`.
- BreadcrumbItem follows the non-menu forms of `Breadcrumbs/BreadcrumbItem.tsx`, its component spec, and two catalog templates at the same pin. See `docs/breadcrumb-item-port.md`.
- Token follows `Token/{Token.tsx,TokenLink.tsx}`, its component spec, and six catalog templates at the same pin. See `docs/token-port.md`.
- Complex Selector follows the caller-rendered popup in `ComplexSelector/ComplexSelector.tsx`, its spec, and the adapted Fruit blend showcase at the same pin. See `docs/complex-selector-port.md`.
- Multi Selector follows the selection contract in `MultiSelector/MultiSelector.tsx`, its spec, and the adapted Columns showcase at the same pin. This checkpoint uses a native listbox. See `docs/multi-selector-port.md`.
- Selector follows the single-choice field contract in `Selector/Selector.tsx`, its spec, and the adapted Fruit showcase at the same pin. The local checkpoint uses a native picker. See `docs/selector-port.md`.
- SelectorOption follows `Selector/SelectorOption.tsx`, its spec, and three adapted catalog arrangements at the same pin. See `docs/selector-option-port.md`.
- Item follows the static row path in `Item/Item.tsx` and its spec at the same pin. See `docs/item-port.md`.
- Tree List follows `TreeList/TreeList.tsx`, `TreeListItem.tsx`, `TreeListTypes.ts`, `hooks/useTreeFocus.ts`, `utils/typeaheadMatch.ts`, its spec, and the adapted Project files showcase at the same pin. See `docs/tree-list-port.md`.
- ListItem follows the static row path in `List/ListItem.tsx` and its spec at the same pin. See `docs/list-item-port.md`.
- List follows the static container path in `List/List.tsx`, its context and spec, and two adapted catalog arrangements at the same pin. See `docs/list-port.md`.
- MetadataList follows `MetadataList/MetadataList.tsx`, its component spec, and five catalog templates at the same pin. See `docs/metadata-list-port.md`.
- MetadataListItem follows `MetadataList/MetadataListItem.tsx`, its component spec, and two catalog templates at the same pin. See `docs/metadata-list-item-port.md`.
- EmptyState follows `EmptyState/EmptyState.tsx`, its component spec, and four catalog templates at the same pin. See `docs/empty-state-port.md`.
- Code Block follows `CodeBlock/CodeBlock.tsx`, its spec, and the adapted `useUser.ts` showcase at the same pin. See `docs/code-block-port.md`.
- Timestamp follows the absolute formats in `Timestamp/Timestamp.tsx`, its spec, and the fixed instant in its showcase at the same pin. Its UTC calendar conversion adapts Howard Hinnant’s public-domain `civil_from_days` algorithm. See `docs/timestamp-port.md`.
- Timer follows `Timer/Timer.tsx`, its component spec, and four catalog templates at the same pin. See `docs/timer-port.md`.
- useIcon follows `Icon/useIcon.{ts,doc.mjs}`, `Icon/Icon.doc.mjs`, `theme/{useTheme.ts,themeRegistry.ts}` and the CLI `Icon/useIconHookUsage.{tsx,doc.mjs}` at the same pin. The Status Row uses actual CheckBadge/ExclamationCircle/NoSymbol artwork from integrity-verified `@heroicons/react` 2.2.0; original module fixtures and hashes are under `tests/fixtures/use-icon/`. No React runtime/package dependency is added.
- useTableRowStatus follows `Table/plugins/rowStatus/useTableRowStatus.{tsx,test.tsx}`, its English API, Table types and the CLI-owned `Table/TableRowStatusTable.{tsx,doc.mjs}` at the same pin. Shared provider-factory resolution adapts `theme/defineTheme.ts` and `Icon/{useIcon.ts,nearestTheme.test.tsx}` under their current owners. `tests/fixtures/row-status/default-icons.tsx` preserves the pinned Meta source verbatim for exact structural SVG checks; no React paint equivalence is inferred.
- useTablePagination follows `Table/plugins/pagination/useTablePagination.tsx`, `Table/useTablePagination.doc.mjs` and `Table/types.ts` at the same pin. The adapted controlled examples retain the Default, Server Side, Page Size Selector, Cursor Based, Position Above/Both, Selection, Playground and Options Matrix cases. See `docs/use-table-pagination-port.md`.
- useContainerReveal follows `hooks/useContainerReveal.{ts,doc.mjs,test.tsx}`, `hooks/containerReveal.stylex.ts`, and the CLI-owned `Hooks/useContainerRevealHookUsage.{tsx,doc.mjs}` at the same pin. The source template metadata is preserved under `tests/fixtures/container-reveal/`; see `docs/use-container-reveal-port.md`.
- useGridFocus follows `hooks/useGridFocus.{ts,doc.mjs,test.tsx}` and the CLI-owned `Hooks/useGridFocusHookUsage.{tsx,doc.mjs}` at the same pin. The Color Swatch Grid retains all sixteen original names/colors and its eight-column keyboard/selection behavior. Calendar framing is a hook consumer, not a completed Calendar migration. See `docs/use-grid-focus-port.md`.
- useImageMode follows `hooks/useImageMode.{ts,doc.mjs,test.ts}` and `packages/cli/assets/templates/blocks/components/Hooks/useImageModeHookUsage.{tsx,doc.mjs}` at the same pin. Its offline night photo in `tests/fixtures/media-theme/moody-scene-horizontal-1.png` is copied from `apps/docsite/public/template-assets/moody-scene-horizontal-1.png` (Git blob `05115dd7bce5a8089c10f560e06cca9e7003bb02`), not a substitute image.
- Thumbnail follows `Thumbnail/Thumbnail.tsx` and its five catalog templates at the same pin. The offline PNGs in `tests/fixtures/thumbnail/` come from the embedded gallery assets. See `docs/thumbnail-port.md`.
- FieldStatus follows `FieldStatus/{FieldStatus.tsx,useFieldStatusAnnouncement.ts}`, the Core and Neutral status tokens and glyphs, and its two catalog templates at the same pin. See `docs/field-status-port.md`.
- Field follows `Field/Field.tsx`, its spec, and four adapted catalog templates at the same pin. See `docs/field-port.md`.
- Date Range Input follows the range value and bounds contract in `DateRangeInput/DateRangeInput.tsx`, its spec, and the adapted Date range showcase at the same pin. The local checkpoint uses native endpoint controls. See `docs/date-range-input-port.md`.
- Date and Time Input follows the native presentation in `DateTimeInput/DateTimeInput.tsx`, its spec, and the adapted Meeting time showcase at the same pin. See `docs/date-time-input-port.md`.
- Calendar follows the single-date path in `Calendar/Calendar.tsx`, its spec, and the adapted April 2026 showcase at the same pin. See `docs/calendar-port.md`.
- Date Input follows the native presentation in `DateInput/DateInput.tsx`, its spec, and the adapted Start date showcase at the same pin. See `docs/date-input-port.md`.
- Time Input follows the native presentation in `TimeInput/TimeInput.tsx`, its spec, and the adapted Time showcase at the same pin. See `docs/time-input-port.md`.
- Number Input follows `NumberInput/NumberInput.tsx`, its spec, and the adapted Quantity showcase at the same pin. See `docs/number-input-port.md`.
- File Input follows the picker mode in `FileInput/FileInput.tsx`, its spec, and the adapted Upload file showcase at the same pin. See `docs/file-input-port.md`.
- FieldLabel follows `Field/FieldLabel.tsx`, the field optionality and input-container hooks, and two catalog arrangements at the same pin. See `docs/field-label-port.md`.
- NavIcon follows `NavIcon/NavIcon.tsx`, its spec, and both catalog templates at the same pin. The showcase adapts fallback glyphs from `Icon/defaultIcons.tsx`. See `docs/nav-icon-port.md`.
- TabMenu follows the navigation picker in `TabList/TabMenu.tsx`, its spec, and the adapted navigation showcase at the same pin. See `docs/tab-menu-port.md`.
- TabList follows `TabList/TabList.tsx` and its spec at the same pin. See `docs/tab-list-port.md`.
- Tab follows `TabList/Tab.tsx`, its spec, and the adapted Tab showcase at the same pin. See `docs/tab-port.md`.
- Pagination follows the Pages and Compact variants of `Pagination/Pagination.tsx`, its spec, and the adapted Variants showcase at the same pin. See `docs/pagination-port.md`.
- Outline follows the fragment navigation and visual indentation in `Outline/Outline.tsx`, its spec, and the adapted showcase at the same pin. See `docs/outline-port.md`.
- ResizeHandle adapts the keyboard and separator behavior in `Resizable/ResizeHandle.tsx` at the same pin. See `docs/resize-handle-port.md`.
- ChatComposer follows the default input and Send/Stop arrangement in `Chat/ChatComposer.tsx`, its spec, and the adapted showcase at the same pin. See `docs/chat-composer-port.md`.
- ChatComposerInput follows the plain-text entry and submission behavior in `Chat/ChatComposerInput.tsx`, its spec, and the adapted showcase at the same pin. See `docs/chat-composer-input-port.md`.
- ChatComposerDrawer follows `Chat/ChatComposerDrawer.tsx`, its spec, and the adapted Collapsible arrangement at the same pin. See `docs/chat-composer-drawer-port.md`.
- ChatToolCalls follows `Chat/ChatToolCalls.tsx`, its spec, and the adapted showcase at the same pin. See `docs/chat-tool-calls-port.md`.
- ChatComposerTokenElement follows the helper in `Chat/ChatComposerInput.tsx`, its spec, and two adapted stories at the same pin. See `docs/chat-composer-token-element-port.md`.
- ChatTokenizedText follows `Chat/ChatTokenizedText.tsx`, its spec, and three catalog templates at the same pin. See `docs/chat-tokenized-text-port.md`.
- ChatDictationButton follows `Chat/ChatDictationButton.tsx`, its spec, and both adapted catalog templates at the same pin. See `docs/chat-dictation-button-port.md`.
- ChatLayout follows `Chat/ChatLayout.tsx`, its spec, and both adapted catalog templates at the same pin. See `docs/chat-layout-port.md`.
- ChatLayoutScrollButton follows `Chat/ChatLayoutScrollButton.tsx`, its spec, and both adapted catalog templates at the same pin. See `docs/chat-layout-scroll-button-port.md`.
- ChatMessageList follows `Chat/ChatMessageList.tsx`, its spec, and three adapted catalog templates at the same pin. See `docs/chat-message-list-port.md`.
- ChatMessageBubble follows `Chat/ChatMessageBubble.tsx`, its spec, and six adapted catalog templates at the same pin. See `docs/chat-message-bubble-port.md`.
- ChatMessage follows `Chat/ChatMessage.tsx`, its spec, and four adapted catalog templates at the same pin. See `docs/chat-message-port.md`.
- ChatMessageMetadata follows `Chat/ChatMessageMetadata.tsx`, its spec, and four adapted catalog templates at the same pin. See `docs/chat-message-metadata-port.md`.
- ChatSendButton follows `Chat/ChatSendButton.tsx`, its spec, and four adapted catalog templates at the same pin. See `docs/chat-send-button-port.md`.
- ChatSystemMessage follows `Chat/ChatSystemMessage.tsx`, its spec, and four adapted catalog templates at the same pin. See `docs/chat-system-message-port.md`.
- AlertDialog follows `AlertDialog/AlertDialog.tsx`, its spec, and the adapted Delete Confirmation arrangement at the same pin. See `docs/alert-dialog-port.md`.
- Dialog follows the native modal behavior in `Dialog/Dialog.tsx`, its spec, and the adapted showcase at the same pin. See `docs/dialog-port.md`.
- DialogHeader follows `Dialog/DialogHeader.tsx`, its spec, and both adapted catalog templates at the same pin. See `docs/dialog-header-port.md`.
- Hover Card follows the desktop preview in `HoverCard/HoverCard.tsx`, its spec, and the adapted Jane Doe showcase at the same pin. See `docs/hover-card-port.md`.
- LayerProvider follows the viewport-inset context in `Layer/LayerProvider.tsx` and its spec at the same pin. See `docs/layer-provider-port.md`.
- Popover follows the caller-rendered trigger path in `Popover/Popover.tsx`, its spec, and the adapted Settings showcase at the same pin. See `docs/popover-port.md`.
- Lightbox adapts `Lightbox/Lightbox.tsx` and its showcase templates. The offline showcase uses the pinned coastline image and resized/transcoded media from `apps/docsite/public/template-assets`. See `docs/lightbox-port.md`.
- Bottom Sheet Switcher follows `BottomSheet/BottomSheetSwitcher.tsx`, its spec, and the adapted review flow at the same pin. See `docs/bottom-sheet-switcher-port.md`.
- Bottom Sheet follows the standalone modal presentation in `BottomSheet/BottomSheet.tsx`, `BottomSheetPanel.tsx`, its spec, and the adapted Filters showcase at the same pin. See `docs/bottom-sheet-port.md`.
- Drawer follows the modal presentation in `Drawer/Drawer.tsx`, its spec, and the adapted Details showcase at the same pin. See `docs/drawer-port.md`.
- DrawerHeader follows `Drawer/DrawerHeader.tsx`, its spec, and three adapted catalog templates at the same pin. See `docs/drawer-header-port.md`.
- NavHeadingMenu follows `NavMenu/NavHeadingMenu.tsx`, its spec, and the adapted product-switcher template at the same pin. See `docs/nav-heading-menu-port.md`.
- NavHeadingMenuItem follows the standalone form of `NavMenu/NavHeadingMenuItem.tsx` and adapts rows from the NavHeadingMenu catalog template at the same pin. See `docs/nav-heading-menu-item-port.md`.
- Overlay follows the desktop and controlled forms of `Overlay/Overlay.tsx`, `Overlay/OverlayScrim.tsx`, and three catalog templates at the same pin. The showcase uses pinned offline artwork. See `docs/overlay-port.md`.
- Power Search follows the typed filter contract in `PowerSearch/PowerSearch.tsx`, its spec, and the adapted Status and Title showcase at the same pin. See `docs/power-search-port.md`.
- Tokenizer follows the local-search behavior in `Tokenizer/Tokenizer.tsx`, its spec, and the adapted Tags showcase at the same pin. See `docs/tokenizer-port.md`.
- Typeahead follows the labeled field in `Typeahead/Typeahead.tsx`, its spec, and the adapted Fruit showcase at the same pin. See `docs/typeahead-port.md`.
- BaseTypeahead follows the local-search path in `Typeahead/BaseTypeahead.tsx`, its spec, and the adapted frameworks showcase at the same pin. See `docs/base-typeahead-port.md`.
- TypeaheadItem follows `Typeahead/TypeaheadItem.tsx`, its spec, and both adapted catalog templates at the same pin. See `docs/typeahead-item-port.md`.
- Command Palette follows the local search arrangement in `CommandPalette/CommandPalette.tsx`, its spec, and the adapted showcase at the same pin. See `docs/command-palette-port.md`.
- CommandPaletteInput follows the standalone path of `CommandPalette/CommandPaletteInput.tsx` and its spec at the same pin. See `docs/command-palette-input-port.md`.
- CommandPaletteItem follows the standalone form of `CommandPalette/CommandPaletteItem.tsx`, its spec, and both adapted catalog templates at the same pin. See `docs/command-palette-item-port.md`.
- CommandPaletteList follows the standalone form of `CommandPalette/CommandPaletteList.tsx`, its spec, and both adapted catalog templates at the same pin. See `docs/command-palette-list-port.md`.
- CommandPaletteFooter follows `CommandPalette/CommandPaletteFooter.tsx`, its spec, and both adapted catalog templates at the same pin. See `docs/command-palette-footer-port.md`.
- CommandPaletteGroup follows `CommandPalette/CommandPaletteGroup.tsx`, its spec, and both adapted catalog templates at the same pin. See `docs/command-palette-group-port.md`.
- CommandPaletteEmpty follows `CommandPalette/CommandPaletteEmpty.tsx`, its spec, and both adapted catalog templates at the same pin. See `docs/command-palette-empty-port.md`.
- InputGroup follows `InputGroup/InputGroup.tsx`, its spec, `groupStyles.ts`, and both catalog templates at the same pin. See `docs/input-group-port.md`.
- InputGroupText follows `InputGroup/InputGroupText.tsx`, its spec, and adapted arrangements from the InputGroup templates at the same pin. See `docs/input-group-text-port.md`.
- Citation follows `Citation/Citation.tsx`, its spec, and three catalog templates at the same pin. See `docs/citation-port.md`.
- Stepper and Step follow `Stepper/Stepper.tsx`, `Step.tsx`, their specs, and the adapted checkout and repository showcases at the same pin. See `docs/stepper-port.md`.
- Segmented Control and Item follow `SegmentedControl/SegmentedControl.tsx`, `SegmentedControlItem.tsx`, the shared context, and the adapted catalog arrangements at the same pin. See `docs/segmented-control-port.md`.
- ToggleButtonGroup follows `ToggleButton/ToggleButtonGroup.tsx`, its spec, and the single- and multi-select catalog arrangements at the same pin. See `docs/toggle-button-group-port.md`.
- Toolbar follows `Toolbar/Toolbar.tsx` and its spec at the same pin. See `docs/toolbar-port.md`.
- ToggleButton follows the standalone form of `ToggleButton/ToggleButton.tsx`, its spec, and adapted catalog examples at the same pin. See `docs/toggle-button-port.md`.
- TopNavMenu follows the desktop menu in `TopNav/TopNavMenu.tsx`, its spec, and the adapted Tools showcase at the same pin. See `docs/top-nav-menu-port.md`.
- TopNavMegaMenu follows the desktop disclosure in `TopNav/TopNavMegaMenu.tsx`, its spec, and the adapted Products showcase at the same pin. See `docs/top-nav-mega-menu-port.md`.
- TopNavMegaMenuItem follows the desktop form of `TopNav/TopNavMegaMenuItem.tsx`, its spec, and both catalog templates at the same pin. See `docs/top-nav-mega-menu-item-port.md`.
- TopNavMegaMenuFeaturedCard follows `TopNav/TopNavMegaMenuFeaturedCard.tsx`, its spec, and both catalog templates at the same pin. See `docs/top-nav-featured-card-port.md`.
- TopNavItem follows the horizontal mode of `TopNav/TopNavItem.tsx`, its spec, and the adapted showcase at the same pin. See `docs/top-nav-item-port.md`.
- TopNav follows the default mode of `TopNav/TopNav.tsx`, its spec, and the adapted showcase at the same pin. See `docs/top-nav-port.md`.
- TopNavHeading follows the non-menu forms of `TopNav/TopNavHeading.tsx`, its spec, and both catalog templates at the same pin. See `docs/top-nav-heading-port.md`.
- InfoTip follows `InfoTip/InfoTip.tsx`, its spec, and three adapted catalog arrangements at the same pin. See `docs/info-tip-port.md`.
- Tooltip's inline-text path follows `Tooltip/Tooltip.tsx`, its spec, and the inline-text catalog arrangement at the same pin. See `docs/tooltip-inline-port.md`.
- TableSelectionToolbar follows `Table/TableSelectionToolbar.tsx` and its spec at the same pin. See `docs/table-selection-toolbar-port.md`.
- Table follows the children-mode portions of `Table/Table.tsx`, `Table/BaseTable.tsx`, and `Table/table.stylex.ts`, its spec, and two adapted catalog templates at the same pin. See `docs/table-port.md`.
- TableRow follows the standalone form of `Table/TableRow.tsx` and its spec at the same pin. See `docs/table-row-port.md`.
- TableHeaderCell follows the standalone form of `Table/TableHeaderCell.tsx` and its spec at the same pin. See `docs/table-header-cell-port.md`.
- TableCell follows the standalone form of `Table/TableCell.tsx` and its spec at the same pin. See `docs/table-cell-port.md`.
- TableBody follows `Table/TableBody.tsx` and its spec at the same pin. See `docs/table-body-port.md`.
- TableFooter follows `Table/TableFooter.tsx` and its spec at the same pin. See `docs/table-footer-port.md`.
- TableHeader follows `Table/TableHeader.tsx` and its spec at the same pin. See `docs/table-header-port.md`.
- AppShell follows the desktop layout in `AppShell/AppShell.tsx`, its spec, and the adapted showcase at the same pin. See `docs/app-shell-port.md`.
- MobileNav follows the native modal drawer in `MobileNav/MobileNav.tsx`, its spec, and the adapted showcase at the same pin. See `docs/mobile-nav-port.md`.
- MobileNavToggle follows `MobileNav/MobileNavToggle.tsx`, the mobile state contract in `AppShell/AppShellMobileContext.tsx`, and both adapted catalog templates at the same pin. See `docs/mobile-nav-toggle-port.md`.
- SideNavCollapseButton follows the controlled form of `SideNav/SideNavCollapseButton.tsx`, its spec, and both catalog templates at the same pin. See `docs/side-nav-collapse-button-port.md`.
- SideNavSection follows `SideNav/SideNavSection.tsx`, its spec, and both catalog templates at the same pin. See `docs/side-nav-section-port.md`.
- SideNav follows the expanded rail in `SideNav/SideNav.tsx`, its spec, and the adapted showcase at the same pin. See `docs/side-nav-port.md`.
- SideNavItem follows the expanded-rail leaf path of `SideNav/SideNavItem.tsx`, its spec, and the adapted showcase at the same pin. See `docs/side-nav-item-port.md`.
- SideNavHeading follows the non-menu forms of `SideNav/SideNavHeading.tsx`, its spec, and both catalog templates at the same pin. See `docs/side-nav-heading-port.md`.
- SyntaxTheme follows `theme/syntax/SyntaxTheme.tsx`, `defineSyntaxTheme.ts`, and `presets.ts` at the same pin. The extracted palette values are from [One Dark Pro](https://github.com/Binaryify/OneDark-Pro) (Binaryify), [Dracula](https://github.com/dracula/visual-studio-code) (Zeno Rocha and contributors), and [GitHub Light](https://github.com/primer/github-vscode-theme) (GitHub Primer team), all MIT-licensed per the pinned upstream palette notices. See `docs/syntax-theme-port.md`.
- MediaTheme follows `theme/MediaTheme.tsx`, its on-media tokens and automatic surface selection, and three catalog templates at the same pin. The offline images are pinned catalog assets. See `docs/media-theme-port.md`.
- FormLayout follows `FormLayout/{FormLayout.tsx,FormLayoutContext.ts}`, its component spec, and five catalog arrangements at the same pin. See `docs/form-layout-port.md`.
- Theme follows the subtree color-scheme behavior in `theme/Theme.tsx`, its spec, and the adapted Warm and Forest showcase at the same pin. See `docs/theme-port.md`.
- InternationalizationProvider follows the locale and catalog scoping in `i18n/InternationalizationProvider.tsx` and its spec at the same pin. See `docs/internationalization-provider-port.md`.
- ContextMenuRadioItem follows the alias in `ContextMenu/index.ts` at the same pin. See `docs/context-menu-radio-item-port.md`.
- ContextMenuRadioGroup follows the alias in `ContextMenu/index.ts` at the same pin. See `docs/context-menu-radio-group-port.md`.
- ContextMenuCheckboxItem follows the alias in `ContextMenu/index.ts` at the same pin. See `docs/context-menu-checkbox-item-port.md`.
- ContextMenuGroup follows the alias in `ContextMenu/index.ts` at the same pin. See `docs/context-menu-group-port.md`.
- Context Menu follows the desktop compound popup in `ContextMenu/ContextMenu.tsx`, its spec, and the adapted Cut/Copy/Paste showcase at the same pin. See `docs/context-menu-port.md`.
- ContextMenuItem follows the alias in `ContextMenu/index.ts`, its spec, and the adapted Basic arrangement at the same pin. See `docs/context-menu-item-port.md`.
- DropdownMenuItem action and destination rows follow `DropdownMenu/DropdownMenuItem.tsx`, its spec, and the Storybook project menu at the same pin. See `docs/dropdown-menu-item-port.md`.
- DropdownMenuCheckboxItem follows `DropdownMenu/DropdownMenuCheckboxItem.tsx` and its spec at the same pin. See `docs/dropdown-menu-checkbox-item-port.md`.
- DropdownMenuRadioItem follows `DropdownMenu/DropdownMenuRadioItem.tsx`, its spec, and the adapted Storybook sort arrangement at the same pin. See `docs/dropdown-menu-radio-item-port.md`.
- DropdownMenuRadioGroup follows `DropdownMenu/DropdownMenuRadioGroup.tsx`, its spec, and the adapted Storybook sort arrangement at the same pin. See `docs/dropdown-menu-radio-group-port.md`.
- DropdownMenuGroup follows `DropdownMenu/DropdownMenuGroup.tsx`, its spec, and both catalog arrangements at the same pin. See `docs/dropdown-menu-group-port.md`.
- More Menu follows the icon-trigger wrapper in `MoreMenu/MoreMenu.tsx`, its spec, and the adapted showcase at the same pin. See `docs/more-menu-port.md`.
- Dropdown Menu Submenu follows `DropdownMenu/DropdownMenuSubMenu.tsx`, its spec, and the adapted `DropdownMenuWithSubmenu.tsx` template at the same pin. See `docs/dropdown-sub-menu-port.md`.
- Dropdown Menu follows the single-level popup in `DropdownMenu/DropdownMenu.tsx`, its spec, and the adapted Actions showcase at the same pin. See `docs/dropdown-menu-port.md`.
- DropdownMenuDivider follows `DropdownMenu/DropdownMenuDivider.tsx` and its component spec at the same pin. See `docs/dropdown-menu-divider-port.md`.
- ScrollableArea follows `ScrollableArea/ScrollableArea.tsx`, `useScrollableArea.ts`, and six catalog arrangements at the same pin. See `docs/scrollable-area-port.md`.
- Layout follows `Layout/Layout.tsx`, the Layout spec, and its seven catalog templates at the same pin. See `docs/layout-port.md`.
- LayoutPanel follows `Layout/{LayoutPanel.tsx,LayoutAreaContext.ts}`, the shared scroll-region contract, and its Navigation and Showcase templates at the same pin. Resize-controller integration remains separate. See `docs/layout-panel-port.md`.
- LayoutContent follows `Layout/{LayoutContent.tsx,LayoutSlotsContext.ts}`, the shared `useScrollRegionProps` and overflow observation contracts, and its Basic and Showcase templates at the same pin. See `docs/layout-content-port.md`.
- LayoutHeader and LayoutFooter follow `Layout/{LayoutHeader.tsx,LayoutFooter.tsx,LayoutDividerContext.ts}`, the shared container padding and block-bleed contracts, and their respective CLI templates at the same pin. See `docs/layout-header-port.md` and `docs/layout-footer-port.md`.
- Section follows `Section/Section.tsx`, the shared Layout padding contract, its specification, and all three Section CLI templates. See `docs/section-port.md`.
- Overflow List follows `OverflowList/OverflowList.tsx`, `hooks/useOverflow.ts`, its spec, and the adapted showcase at the same pin. See `docs/overflow-list-port.md`.
- Carousel follows `Carousel/Carousel.tsx`, its spec, and the adapted Workflow steps showcase at the same pin. See `docs/carousel-port.md`.
- Center follows `Center/Center.tsx`, its specification, and all three Center CLI templates at the same pin. See `docs/center-port.md`.
- Grid follows `Grid/Grid.tsx`, its authoritative specification and five CLI templates at the same pin. GridSpan follows `Grid/GridSpan.tsx`, its specification, and both GridSpan CLI templates. The Grid resize example uses a native range input; no public ResizeHandle port is claimed. See `docs/grid-port.md`.
- The showcase's named AspectRatio, Blockquote, Grid, Stack, Badge, Button, ButtonGroup, Card, ClickableCard, SelectableCard, Divider, IconButton, Kbd, Link, ProgressBar, Skeleton, Spinner, and StatusDot patterns are adapted from their directories under `packages/cli/assets/templates/blocks/components/` at the same revision.

Upstream license:

```text
MIT License

Copyright (c) 2026 Meta Platforms, Inc.

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

Inline Code (`src/code/`, its CSS, example and source-projection fixture) additionally
follows `packages/core/src/Code/` and the four CLI `components/Code/` templates
at the same pinned revision. Shared typography tokens remain theme-owned.

## Heroicons (showcase glyphs only)

- `examples/showcase/use_container_reveal.rs` uses the pinned row-actions template's Pencil and Trash outline paths from `@heroicons/react` 2.2.0 (archive integrity verified). No package dependency is installed.

- `examples/showcase/top_nav_menu.rs` and its source-derived replay fixtures use the pinned templates' Chart Bar, Cog 6 Tooth, Users, and Magnifying Glass outline paths.

- `examples/showcase/breadcrumb_item.rs` includes the original Showcase's Home outline path.
- `examples/showcase/button_group.rs` includes the clipboard-document, scissors, clipboard, and chevron-down outline SVG paths used by the original named showcase.
- `examples/showcase/center.rs` includes the bold, italic, underline, list-bullet, link, photo, and inbox outline glyphs.
- `examples/showcase/chat_system_message.rs` includes the User Plus, User Minus, Lock Closed, Sparkles, Shield Check, and Check Circle outline glyphs from the named templates.
- `examples/showcase/icon_button.rs` also includes the original floating template's Plus outline path.
- `examples/showcase/section.rs` includes the original Check solid glyph.
- `examples/showcase/visually_hidden.rs` includes the original Arrow Down Tray, Share, Trash, Speaker Wave, Arrow Up, and Arrow Down glyphs.
- Source: https://github.com/tailwindlabs/heroicons/tree/v2.2.0/optimized/24
- Copyright (c) Tailwind Labs, Inc.
- MIT license; full text in [assets/licenses/heroicons.txt](assets/licenses/heroicons.txt).
- This copies licensed SVG data; it adds no Rust/npm dependency or network service.

## Lucide / Feather artwork

- `src/indicator/check_indicator.rs` uses the Lucide Check path for the default glyph.
- `src/field_status/component.rs` uses Lucide circle-check, circle-x, and triangle-alert artwork for the Neutral status glyphs.

- `examples/showcase/icon_button.rs` copies Neutral's Search, Copy, Info, Menu, X, MoreHorizontal, and Wrench SVG artwork, as measured from the original named examples.
- `examples/showcase/nav_icon.rs` uses Search, Calendar, and Wrench from the pinned Neutral mapping and its locked `lucide-react` 1.67.0.
- `examples/showcase/top_nav_heading.rs` uses Columns (Columns2) from the pinned Neutral mapping and its locked `lucide-react` 1.67.0.
- `src/toast/pattern.rs` uses the same Neutral X artwork for the private demo dismiss control.
- `examples/showcase/link.rs` registers Neutral's ExternalLink artwork through the Icon-owned global extension seam. The library's fallback remains the original Meta Astryx SVG.
- Source mapping: Meta Astryx's pinned `packages/themes/neutral/src/icons.tsx`; its package declares `lucide-react` `^1.66.0`.
- Lucide: https://github.com/lucide-icons/lucide, copyright (c) 2026 Lucide Icons and Contributors, ISC license.
- Feather-derived icons retain copyright (c) 2013-present Cole Bemis and the MIT license.
- Complete notices: [assets/licenses/lucide.txt](assets/licenses/lucide.txt), including both licenses and the upstream Feather-derived icon list.
- Only SVG artwork is copied from Lucide. No Lucide package dependency or runtime font/network service is added.

## Figtree font (showcase only)

- File: `assets/fonts/Figtree-latin.woff2`.
- Copyright 2022 The Figtree Project Authors (https://github.com/erikdkennedy/figtree).
- License: SIL Open Font License 1.1; complete text in [assets/fonts/OFL.txt](assets/fonts/OFL.txt).
- Source: https://fonts.gstatic.com/s/figtree/v9/_Xms-HUzqDCFdgfMm4S9DaRvzig.woff2, the Latin variable font served by Google Fonts for Figtree.
- Bundled locally for deterministic showcase typography. Button itself inherits the application's font and does not download fonts.
