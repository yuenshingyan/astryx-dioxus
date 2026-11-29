# Avatar checkpoint

Avatar renders a static image semantic, native button, or provider-backed link. It resolves the named and numeric size scales, clips only the face, and falls back from the primary source to the secondary source, initials, or the person glyph. Its status slot supplies reactive size context and collects labels from nested AvatarStatusDot components after mount. `status_label` also supports explicit server-rendered names and custom status elements. Caller ARIA naming takes precedence.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `Avatar.tsx` (Git blob `8107a024b0c74703c988546e264e725360c95b99`), `Avatar.spec.md` (`6c262f6305d146e4b32304f7b9626db43877a9f4`), and the catalog templates. The image examples use pinned offline portraits. [AvatarGroup](avatar-group-port.md) supplies group geometry.

At the initial checkpoint, all five standard Rust checks passed. Chrome verified the offline fallback chain, wrapped status-label updates and removal, reactive sizing, and button activation. The standalone AvatarStatusDot and showcase navigation regressions also passed. This evidence predates the follow-up below.

FR2 follow-up: an empty `src` or `fallback_src` is treated as absent, matching the pinned source. Nonempty sources are still used as supplied (no trimming), with failure tracked per source. The focused SSR regression checks the immediate fallback photo and default icon without waiting for an image error; it does not exercise browser loading or retry.

## Status name gate

Both supplied blobs match the pinned Git tree. FR5 reads a directly passed element's `label` during render, before any child report. In Dioxus 0.7.10, Avatar receives an `Element`; the direct component's `VComponent::props` is crate-private and the public mounted-scope accessors are too late for first-render naming. The existing report runs in an effect and schedules an Avatar rerender, so it does not establish upstream PR1's before-paint/no-rerender behavior.

**Decision needed:** accept explicit `status_label` as the first-render/SSR contract, or approve a way to pass label metadata at slot construction (or wait for supported Dioxus prop access). With current boundaries, even a directly supplied AvatarStatusDot only reports after mount. Custom status components must supply `status_label` or contain an AvatarStatusDot.

`tests/avatar.rs` adds root-markup assertions for explicit SSR status and caller naming, plus VirtualDom coverage for direct and wrapped mount, rename, blank label, removal and remount. The focused run was blocked compiling the library by `No space left on device`; these new assertions are not verified. They check rendered attributes, not a browser accessibility tree or speech.

## Pinned-source follow-up

Compared the component, spec, and nine `.doc.mjs`/`.tsx` template pairs at the pinned revision. The existing named/numeric sizes, group override, logical status placement, link/button roots, and group-owned roving markers needed no implementation change. Avatar now warns once per mount in development when an interactive root has no meaningful `alt`, `name`, or caller ARIA name; a status label alone is not an identity.

The tooltip uses the existing Tooltip renderer and places the rendered surface beside the Avatar root. Default name text is visual only, including when the accessible name uses `alt` or status. A custom override adds its tooltip ID after caller descriptions. Blank text renders nothing. Use `AvatarTooltip::None` when an outer overlay owns the trigger.

All nine patterns are in the Avatar showcase: Fallback Chain, Group, Initials, Interactive, Showcase, Tooltip, User Card, Photo, and Status Dot. The showcase adds a small initials example and a missing-photo case alongside the pinned portraits, uses Toast for the interactive action, and uses a caller-owned HoverCard to demonstrate opting out of the automatic tooltip.

Remaining:

- FR3: initials recognize Unicode 17.0 extended pictographs and regional indicators and retain common emoji sequences (flags, modifiers, keycaps, ZWJ). Full extended grapheme segmentation (including decomposed text and Indic clusters) and exact Unicode letter/number classification remain open. No segmentation dependency was added.
- FR5/PR1: automatic first-render direct status naming and before-paint wrapped status composition without an Avatar rerender remain open (see the status name gate above). Composition uses the English ordering rather than the pinned translator.
- Verify the new diagnostic, tooltip lifecycle and accessible descriptions, image/initial/icon transitions, circle/corner placement in both directions, roving focus, focus ring, and all nine rendered examples. Full Tooltip timing/presentation parity, published screenshots, other browsers, and manual assistive technology remain unverified.

For this follow-up, the standalone Rust initials smoke check, rustfmt, CSS bundle freshness, JavaScript syntax, and Git whitespace checks passed. Cargo and browsers were not run. The migration checklist remains open.

```sh
SHOWCASE_URL=http://127.0.0.1:8139 node tests/avatar.browser.mjs
```
