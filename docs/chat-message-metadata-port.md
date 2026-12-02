# ChatMessageMetadata checkpoint

`src/chat/chat_message_metadata.rs` composes optional timestamp, footer, and delivery status, with dots only between present slots. User rows reverse visual order without changing DOM order. The status caption is visible text with a decorative icon; it does not add a live region or the upstream generic-span `aria-label`, which the pinned spec identifies as unsupported. Sending pulses in CSS and respects reduced motion. Callers can supply a localized caption.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `Chat/ChatMessageMetadata.tsx` (`35b1a4a85d4e9278b6be80f01186b6166f77f5e7`), its spec (`fda4157c86bf01f5506af38d424030878542c00e`), tests, English doc, and four CLI templates. [ChatMessage](chat-message-port.md) supplies sender context. For status captions, a nonblank `status_label` takes precedence over the nearest InternationalizationProvider catalog, with English as the fallback.

## Existing behavior (verification only)

- **01:** All five delivery states already render a decorative icon and visible caption. Omitting `status` adds nothing.
- **02:** Both slots already accept caller-supplied elements, including text and [Timestamp](timestamp-port.md). Place the row under the message content or in the last bubble’s metadata slot, not both. Model labels and action controls belong in the caller’s footer.
- **03:** An absent slot, empty RSX (such as a false condition), or empty string adds no separator; `0` interpolated as text stays visible. The existing Dioxus presence helper checks text, placeholders, and fragment roots, but does not render caller components to inspect their output. Composite controls retain caller-supplied names and behavior.

## Named examples

`examples/showcase/chat_message_metadata.rs` restores the saved template work from `15da7a4` and uses the now-available `TimestampFormat::Time` and `TimestampFormat::Relative` rather than implementing formatting in the showcase. Absolute preview times use UTC; the relative caption is computed against the viewer’s current time from the original sample instant.

- **04 — Footer Actions:** Q1 transcript with Copy, Retry, both reactions, and the GPT-4o model label.
- **05 — Showcase:** error with Retry, a read receipt, and the full assistant footer with Claude Opus 4.6.
- **06 — Status:** all five delivery states, each with a timestamp.
- **07 — Timestamps:** absolute and relative timestamps, with no status or footer.

The examples use `ChatMessageBubble.metadata` and inherit sender alignment. Copy writes the relevant demo reply to the clipboard and reports success or failure via Toast; Retry and both reaction controls report demo feedback without network operations. The examples use the Clipboard Document, Arrow Path, Hand Thumb Up, and Hand Thumb Down outline paths from [Heroicons](https://github.com/tailwindlabs/heroicons/tree/v2.2.0/optimized/24/outline), copyright Tailwind Labs, Inc., under the [MIT license](../assets/licenses/heroicons.txt).

## Verification pending

Earlier revisions passed the standard Rust checks and covered empty slots, separators, sender order, status captions, and accessibility-tree exposure in SSR and Chrome. Added SSR cases for omitted scalars, zero in both slots, and caller-owned names. The revised browser regression covers the four template arrangements, semantic times, status icons, keyboard activation, and clipboard success/failure with a mock. Rust builds, SSR and browser execution were deferred to the coordinator. Published visual parity, the real system clipboard, and manual assistive technology remain unverified; leave the checklist open.

## Closure follow-up: 01–04

The metadata files at the supplied recovery tip `f8e2af30` match this assignment’s baseline. That tip itself changes Stack Toast verification; the metadata showcase recovery is already present in `b04ba743`, which restores the patterns from `15da7a4`. No component or showcase changes were needed.

The focused SSR suite checks both documented placements for a plain timestamp and the absence of a stray dot before a status when both scalar slots are empty. The browser suite also checks each status’s corresponding visible caption and decorative glyph, and compares the Footer Actions transcript, timestamp values, read receipt, and four assistant action icons to the [pinned template](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/cli/assets/templates/blocks/components/ChatMessageMetadata/ChatMessageMetadataFooter.tsx). These checks supplement the existing model, accessible button name, keyboard activation, mock clipboard, and toast assertions. They are not a visual comparison. The coordinator runs both suites.

The first coordinator run passed all nine SSR tests but failed the timestamp-only browser assertion: the relative Timestamp mounts its own details popover beside the timestamp span. The repaired assertion excludes only that anchor-linked surface and still rejects any additional metadata slot or separator. The coordinator must rerun the browser suite.

**BLOCKED (04, appearance):** No reproducible raster reference for the pinned Footer Actions template is available in the worktree. Supply lossless captures from the template built at `476a3153417dbf75c565f7df05b0784e94ddd59e`, or a runnable local build of that template for the coordinator to capture. Record the theme and color scheme, font assets, viewport and crop, DPR, browser version, locale and timezone, and render the resting state with fonts loaded and no focused controls or toasts. Compare the port’s screenshot against that reference under the same conditions; DOM checks do not close the appearance requirement.

The shared `THIRD_PARTY_NOTICES.md` is outside this assignment; the coordinator can add this showcase’s four SVG paths to its existing Heroicons inventory.

## Closure follow-up: 05–07

The saved result (`b04ba743`, recorded in the queue at `f8e2af30`) already implements all three examples from the pinned CLI templates. The browser suite now compares each template’s transcript and bubble metadata to the rendered example: error Retry, read receipt, and full assistant footer (05); five ordered captions and decorative icons paired with 10:15 AM (06); and timestamp-only rows reading 2:30 PM and 2 hours ago (07). The test fixes the clock at `2026-04-28T18:45:00Z` and uses UTC and US English. It also drives each Showcase action with Enter and checks feedback and mock clipboard payloads. No component or showcase changes were needed. The coordinator runs the browser suite; the assertions are not visual comparisons.

**BLOCKED (05–07, appearance):** Supply lossless reference screenshots of `ChatMessageMetadataShowcase.tsx`, `ChatMessageMetadataStatus.tsx`, and `ChatMessageMetadataTimestamp.tsx` rendered from `476a3153417dbf75c565f7df05b0784e94ddd59e`, or a runnable local build of those pinned templates for coordinator capture. Record the surrounding frame and crop, viewport and DPR, browser version, active theme and color scheme, and loaded fonts. Use US English, UTC, a clock fixed at `2026-04-28T18:45:00Z`, and reduced motion to keep the sending pulse still. Capture resting states with no focus, hover card, or toast. Then compare the port’s screenshots against those captures under identical conditions.
