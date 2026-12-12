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

## Closure assignment Avatar-closure-01

Reviewed AGENTS.md, all four Avatar-family port notes, `docs/queue-recovery.md`,
and saved tip `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (only Stack Toast
verification changes). Re-fetched `Avatar.tsx` and `Avatar.spec.md` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`; their Git blob hashes match the
references above. Inspected the current component, initials logic, and focused
Rust/browser tests. No production changes were needed for the existing behavior.

New executable SSR suite `avatar_closure` adds assertions for every named/numeric
group size overriding an explicit child size; all three shape selectors and a
status slot outside the clipping face; primary/secondary source precedence with
decorative image alt; public first/last valid-word initials including punctuation,
digits and common emoji sequences, and icon fallback for no valid initials;
explicit `Name`, nameless custom text, absent-name suppression and explicit opt-out.
Existing `avatar` verifies default sizes/tooltips, image failures, circle/rounded
status placement in LTR/RTL and actual hover/focus opening; `avatar_group` verifies
group overrides and explicit opt-out under consumer Tooltip/HoverCard. These
assertions do not prove raster parity. Square placement uses the same corner CSS
as rounded, but no live square-placement assertion is claimed here.

**BLOCKED — full Avatar:03 parity:** `initials.rs` still uses scalar letter/number
classification and a partial emoji-cluster algorithm. Full Unicode general
category and grapheme-cluster support needs an approved dependency (and permission
to update `Cargo.toml`/`Cargo.lock`, outside the allowed files), or an approved
complete dependency-free Unicode implementation. Existing common-case assertions
do not close decomposed/Indic grapheme fidelity.

**BLOCKED — pinned appearance for Avatar:01/:02:** no reproducible executed
upstream Avatar size/shape/status reference capture set is supplied. Prerequisite:
provide captures from the pin with viewport, DPR, fonts, theme and state metadata,
and a permitted reference location; then compare matching port captures with an
actual image comparison test. No DOM/geometry assertion is presented as visual
parity, and no placeholder visual test was added.

Only standalone rustfmt, existing browser-suite syntax checks, JSON validation,
and Git whitespace checks were run locally. Cargo, Chrome, services, browser
assertions, manual devices and spoken output were not run. The coordinator owns
the declared Rust/browser executions and parent closure.

### Integration assertion repair

The coordinator's focused Rust run passed `avatar` (8 tests) and four of five
`avatar_closure` tests, then failed the initials assertion because Dioxus SSR
encoded CSS quotes as `&#34;`, not `&quot;`. The assertion now normalizes both
quote entities before checking the exact initials CSS value; icon and image
assertions remain unchanged. Production code is unchanged. Standalone rustfmt,
JSON parsing and Git whitespace checks passed locally; Cargo and browser reruns
remain coordinator-owned. The Unicode and reference-capture blockers above remain.

## Closure assignment Avatar-closure-05

Reviewed AGENTS.md, all Avatar-family port notes, recovery notes and saved Git
result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verification only).
Re-fetched Avatar component/spec and Fallback Chain metadata/source at
`476a3153417dbf75c565f7df05b0784e94ddd59e`, checking their Git blob hashes.
Fallback Chain metadata/source are `16c6dedd6814528b3ef1c03b6bdc8bd1c704f98d`
and `690fa2ec7cd82e136c4841d2ef8fab2764166dea`. Existing production behavior
already implements the assigned root modes, mounted status reporting, decorative
initials, group roving and four fallback rows; no production code changed.

Focused additions (execution remains coordinator-owned):

- `avatar::links_and_actions_keep_native_roles_and_accessible_names` now also
  asserts native target/rel forwarding and no href on the button. Existing
  assertions cover provider routing, explicit renderer precedence and alt override.
- `avatar::initials_are_decorative_for_static_link_and_button_roots` asserts
  all three roots' names, hidden picture content, CSS initials and no initials
  text node. `avatar::development_warning_requires_identity_not_just_status_and_fires_once`
  captures the actual diagnostic from an isolated test subprocess: two unnamed
  interactive mounts (including status-only) warn once, named/caller-ARIA/static
  controls do not; release builds expect no development diagnostic.
- `avatar_closure::fallback_chain_showcase_preserves_the_four_pinned_cases_in_order`
  renders the actual showcase and checks the four row labels/order, lg sizes,
  names/decorative semantics and initial primary selection. `avatar` browser
  now asserts the four settled photo/photo/initials/icon states and labels in
  order, loaded decorative images, secondary selection after primary failure,
  and no exposed initials descendants in Chrome's AX tree.
- `avatar_group` browser adds real Tab exit and Shift+Tab reentry to its existing
  one-tabstop and LTR/RTL arrow/wrap assertions. Existing `avatar` Rust/browser
  suites cover wrapped status mount, rename, blank, removal and remount.

**BLOCKED — Avatar:06 full pinned timing:** automatic direct first-render and
wrapped before-paint status naming without parent rerender needs the approved
slot metadata/renderer adaptation described in the status name gate above.
Mounted composition and explicit `status_label` do not prove that contract.

**BLOCKED — Avatar:08 pinned appearance:** no reproducible executed upstream
Fallback Chain reference captures with viewport, DPR, fonts, theme and state
metadata are supplied. Provide those captures and a permitted reference location,
then compare matching port captures with an actual image-comparison test. The
new DOM/AX checks are behavioral evidence only, not visual parity. No placeholder
raster test or self-comparison was added.

No Cargo, Chrome, service, manual device or speech check was run. Local standalone
rustfmt, JavaScript syntax, JSON parsing and Git whitespace checks are recorded
in this assignment's evidence; parent closure remains coordinator-owned.

## Closure assignment Avatar-closure-09

Reviewed AGENTS.md, all four family port notes, recovery notes and saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verifier changes only).
Fetched and read the four assigned catalog metadata/source pairs at
`476a3153417dbf75c565f7df05b0784e94ddd59e`, verifying Git blob hashes:

| Recipe | Metadata | TSX |
| --- | --- | --- |
| Group | `c717f14271c56b90e68bd5953be5ae98e398548b` | `1db91b81b90757ced46fbdedca7a5e9e22d3416c` |
| Initials | `95910e88b13735d32eb50b4bd14d9fdb927593e6` | `41f00736506809f9e47b0b0bfe66cc79dbeb2bf8` |
| Interactive | `a8de1e55ba4cae5610b60cf0c3ab2d8c3908491e` | `7ad9577091e79ff7c9d574447616267cffc22114` |
| Showcase | `b5db2093018ce02d9dbae48bcfd7f99706307b5a` | `0c691dbb5dc393ee2dbce596fc9f8392d6ec1fb1` |

The existing implementation and showcase already supply all four arrangements;
no production code, CSS, or examples changed. The Showcase preserves the pin's
four XL photos and adds a medium John Doe initials avatar. The pin itself does
not display every size in this recipe; the separate Photo row and existing size
matrix exercise those alternatives.

Added four actual-showcase SSR tests to `avatar_closure`: participant order,
large group sizing and +3/+8 names/content; four initials/name/note cases;
native named link/button, URL/target/rel/type and XL size; four decorative photos,
success/error status slots and the supplemental medium initials example.
New browser suite `avatar_closure` checks both assigned facepiles in LTR/RTL
(12px overlap, 52px ring-inclusive height, loaded photos, names/counts and no
static tab stops), exact generated JD/A/BJ/DC initials with their captions,
and settled Showcase photo/size/status composition. Existing executable browser
suite `avatar` already asserts native AX link/button roles, Tab progression,
`:focus-visible` with a nonzero visible outline on both roots, and Enter
activation producing the profile toast. These checks await coordinator execution.

**BLOCKED — pinned appearance for Avatar:09–:12:** no reproducible upstream
rendered reference capture set for these four recipes is supplied. Portrait
assets are not reference captures. Provide captures from an executed build at
the pin, including viewport, DPR, theme, font and state metadata (including
keyboard focus for Interactive), and a permitted reference location; then run
matching port captures through a real image-comparison test. No DOM or geometry
assertion above is a raster comparison, and no placeholder comparison was added.

Local validation: standalone rustfmt, JavaScript syntax checks for `avatar` and
`avatar_closure`, JSON parsing and Git whitespace checks. No Cargo, Chrome,
preview service, browser assertions, manual device checks or spoken-output
checks ran here. The coordinator owns the declared suites and parent closure.

## Closure assignment Avatar-closure-13

Reviewed AGENTS.md, all four family port notes, recovery notes and saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verifier only).
Re-fetched and read the four assigned catalog metadata/TSX pairs at
`476a3153417dbf75c565f7df05b0784e94ddd59e`, verifying their Git blob hashes:

| Recipe | Metadata | TSX |
| --- | --- | --- |
| Tooltip | `cd8660677e5fa92852e2f7a03e494a6274215761` | `55e192379b5c218f1a8fe059e499380d7721cc65` |
| User Card | `5649166cbfe34eb1af2d4fa5e0e5e45e0709b0ac` | `686f3a2d933eee7a47351445e32e6644b61acebc` |
| Photo | `ada9643e2726a4fe707550fcaff010edd71f31ef` | `3869c6e2c191fd711c3945713ad29c91ed4effb4` |
| Status Dot | `2352f884e5812dbc23a6c211922431293e29413f` | `f4b05d78cb9e57090336650bd2173a445fde3f93` |

Existing tooltip modes, photo error handling and all four arrangements already
exist; production, CSS and showcase code are unchanged. User Card retains the
existing human-readable Online/Offline/Busy labels rather than the pin's
success/neutral/error label strings; membership, role text and variants match.
The disabled-tooltip preview and failed-photo example supplement the pin's TSX
and demonstrate the alternatives specified by its metadata.

Added three actual-showcase SSR tests to `avatar_closure`: ordered four photo
sizes and supplemental failure source; three avatar/name/role rows including
bold/secondary text; and three XL availability variants and labels. Extended its
browser suite to assert loaded photo dimensions, actual failed-photo AP fallback,
settled availability names/variants, and user-card text pairs, horizontal avatar
placement and stacked bold name/supporting secondary role. Existing `avatar`
Rust/browser tests already assert automatic/custom/disabled tooltip contracts,
hover/focus opening, Escape/leave closing, AX custom description and suppression
under caller HoverCard. No duplicate production behavior was introduced.

**BLOCKED — pinned appearance for Avatar:13–:16:** no reproducible executed
upstream reference captures for these four recipes are supplied. Provide captures
from the pin with viewport, DPR, fonts, theme and state metadata, including
open tooltip and failed-photo states, and a permitted reference location; then
compare corresponding port captures using an actual image-comparison test.
Portraits and DOM/geometry assertions are not visual comparisons. The existing
isolated status-dot raster suite does not compare this recipe composition.

Local checks: standalone rustfmt, JavaScript syntax checks for `avatar` and
`avatar_closure`, JSON parsing and Git whitespace checks. Cargo, Chrome, preview
services and browser assertions were not run, as requested. No manual device or
spoken-output checks are claimed. The coordinator owns declared suite execution
and parent closure; evidence is in `closure-evidence/Avatar-closure-13.json`.

## Agent-03 checklist pass

Rechecked `Avatar.tsx` and `Avatar.spec.md` against their pinned Git blobs, and read all nine catalog metadata/TSX pairs. All nine arrangements already exist in `examples/showcase/avatar.rs`; no template was duplicated. The showcase now uses the catalog's Initials, Fallback Chain, and Status Dot names, and its wrapped status demo exposes both circle and rounded placement while changing size and label.

**Implemented — Avatar:03.** Initials now split words using the pinned source's whitespace rules (including U+FEFF but not U+0085). Focused cases cover punctuation-only names, skipped words, digits, flags, keycaps, and joined emoji.

**Verification only — Avatar:01, :02, :04–:16 and the existing :03 fallback chain.** The size/shape resolution, tooltip modes, native and provider-backed roots, mounted wrapped status reporting, decorative initials, and group roving behavior were already present. Added SSR assertions for the size scale, shape defaults and selectors, router precedence and attributes, and tooltip naming and descriptions. Browser assertions cover fallback including the Photo example, wrapped status names and edge placement in both directions, Chrome AX names and descriptions, hover/focus tooltip behavior, explicit opt-out under HoverCard, and keyboard focus/activation. Group override and roving coverage remains in `tests/avatar_group.rs` and `tests/avatar_group.browser.mjs`. The existing development warning, full visual comparison of the examples, other browsers, and manual assistive technology still need live verification.

**Blocked fidelity items.** Full Unicode grapheme and general-category parity (:03) needs approval for Unicode support; the dependency route requires `Cargo.toml` and `Cargo.lock`, both outside this assignment. Automatic status naming on the first render and before paint without a rerender (:06) still needs the status name gate decision above. Mounted label composition works through wrappers; `status_label` remains the explicit first-render option. Neither gap is a passing result.

Local checks: rustfmt, JavaScript syntax, and Git whitespace only. The coordinator owns Rust and browser runs and CSS bundling; no browser, Rust build, or service was started here.

```sh
SHOWCASE_URL=http://127.0.0.1:8139 node tests/avatar.browser.mjs
```
