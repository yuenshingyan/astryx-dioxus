# useLightbox assigned-contract port

## Trigger closure follow-up (useLightbox-closure-05)

Reviewed the saved result and recovery notes above again. Verified the cached
upstream hook and doc against the pinned tree's blob hashes
`22044d4c5d997b4f6615ccc5474ad07e2a372bb4` and
`df0f136fef54ac944d70e72d276762c11046300a`. The existing public hook already
implements requirements 05–07; no production code was changed.

The Gallery Grid now also renders a default `trigger_props()` thumbnail alongside
its indexed thumbnails and the same single returned viewer. Rust suite
`use_lightbox`, test `hook_trigger_contract_has_button_semantics_and_indexed_wiring`,
now asserts the rendered role/tabindex/popup attributes for both trigger forms,
one dialog, and no closed-state image. Existing state tests remain unchanged.
New browser suite `use_lightbox_closure` exercises actual mouse click, Enter and
Space on both trigger forms, exact media/counters (indexed 3/6, default 1/6), next
and previous navigation, hook-observable expanded state, one modal/active image,
initial close-button focus, Escape/close-button dismissal, and originating-trigger
focus restoration. Indexed activation runs first so default activation also proves
reset to zero after retaining a nonzero index on dismissal.

Standalone rustfmt, Node syntax and diff whitespace checks are local checks only;
Cargo and Chrome are deliberately not run. Coordinator execution is required for
Rust `use_lightbox` and browser `use_lightbox_closure` (existing `use_lightbox` and
`lightbox` suites remain relevant). This is behavioral coverage, not an appearance
comparison; no pinned visual parity, device testing or spoken output is claimed.

### SSR assertion repair (checkpoint `4c878059651b5b02edd152ae1b6f94e009d66663`)

The coordinator reported three hook tests passing and the trigger-contract test
failing because Dioxus SSR serializes the numeric attribute as `tabindex=0`, not
`tabindex="0"`. The test now tokenizes attributes and counts exactly two zero-valued
`tabindex` attributes, accepting quoted or unquoted zero but not nonzero values.
Role, popup, single-dialog and closed-media assertions remain unchanged. No
production code changed. Standalone rustfmt, a quoted/unquoted/nonzero fixture
check and `git diff --check` passed locally. Cargo and Chrome were not run;
the coordinator must rerun the declared suites.

## Reference and recovery

Read `packages/core/src/Lightbox/useLightbox.tsx` and `useLightbox.doc.mjs` at
Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`.
The hook remains under the upstream Lightbox owner (`src/lightbox/use_lightbox.rs`).
Reviewed saved Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`: it changes only
Stack Toast queue verification, not useLightbox. `docs/queue-recovery.md` lists no
useLightbox recovery. The initial implementation had only a showcase-local
`use_gallery_lightbox`; no standalone public hook or hook-specific suites existed.

## Rust adaptation

`use_lightbox(UseLightboxOptions::new(media))` requires media. Supply a single
`LightboxItem`, a `Vec<LightboxItem>`, or an array. This is the existing configured
viewer's equivalent of upstream `LightboxMedia`; the legacy Rust `LightboxMedia`
remains an image-only, rich-caption compatibility API and is not renamed or broken.
Media URLs and descriptions come from the caller; the hook has no fixed resources.

Options `has_zoom` and `has_auto_play` both default to false. Images use the
existing fitted stage; opt-in zoom supports double-click, Enter, Space, + and -,
then drag/arrows pan. Videos retain native inline playback controls, never acquire
image zoom handlers, and request autoplay only when configured. Browser autoplay
policy still applies; the browser assertion opens with user activation.

The hook owns visibility/index signals, initially false/zero. `open(None)` always
opens at zero; `open(Some(index))` selects a gallery position. `close()` dismisses
without resetting the index. Render `element` once. The viewer is index-controlled
by these signals: its existing uncontrolled fallback is not maintained as another
active index. Navigation and viewer dismissal write back to the same hook signals.
Use `trigger_props()` or `get_trigger_props(index)` for click/Enter/Space wiring.

The Gallery Grid, Video, and Zoom showcase examples now exercise this public hook
instead of local duplicate state. Gallery Grid also exposes default-open and
hook-close actions for executable ownership assertions.

## Declared verification (coordinator execution required)

- Rust `use_lightbox`: `hook_owns_visibility_index_and_reopening_defaults_to_zero`
  checks initial closure, indexed open, media selection, close retaining position,
  and default reopen resetting to zero. Single-item, image zoom default/opt-in,
  native video, autoplay false/true, media unmount, and trigger-contract tests cover
  the forwarded options with arbitrary caller URLs.
- Browser `use_lightbox`: checks indexed Gallery Grid activation, navigation
  updating the hook's observable expanded item, hook-close, default reopening,
  viewer dismissal, default paused video, autoplay progress on activated opening,
  and video zoom exclusion even when requested.
- Existing executable Rust `lightbox` and browser `lightbox` suites remain declared.
  The latter now drives hook-backed Zoom and Video examples: it asserts 2x scaling
  after double-click, drag/arrow transform changes, Enter/Space/+/- transitions,
  native playback, trigger keys, and dismissal/focus restoration.

Locally checked standalone rustfmt, both browser scripts' syntax, and diff whitespace.
Cargo and Chrome were not run, per assignment. No device or spoken-output checks
are claimed. This assignment changes state/wiring, not presentation. It claims no
pinned appearance parity; no DOM assertion is presented as a raster comparison.
Parent Lightbox presentation limitations in `lightbox-port.md` remain open.

## Integration repair investigation

The coordinator's check log for checkpoint `add6696760ab51932596643b9b68fdbff3162894`
reports all seven `lightbox` and four `use_lightbox` Rust tests passing. Browser
`lightbox` timed out on its first controlled-gallery selection (Modern building,
2 / 4, decoded image), before reaching the public-hook checks; browser
`use_lightbox` was not reached. The log contains no actual modal, image, or counter
values, so it does not establish which condition failed. The controlled-gallery
showcase and viewer were not changed by the hook contribution.

The browser wait now retains every original condition and, on failure, reports
all dialogs' requested/native/modal open state, image URL/decoded width/completion,
counter, and focused element, with the original timeout as its cause. A Node-only
mock check verifies successful waits remain unchanged and failing waits preserve
the cause and include the actual selection/loading diagnostics. No production
repair is justified from the available log, and none is claimed.

### Counter-selector repair (checkpoint `8fa414417669e2a5f309d8daa39eb2dd1ac75586`)

The supplied rerun resolves the ambiguity: the modal was open, Modern building
was decoded (`naturalWidth: 1000`), and the dialog contained `2 / 4`, but the
selected counter was empty. Each navigation Button contains its own empty
`role="status"` indicator (`src/button/button.rs`). The descendant selector picked
that indicator before the actual pager, a direct child of the navigation row
(`src/lightbox/component.rs`). This is a test-selector failure, not missing hook
behavior.

Both browser suites and the failure diagnostic now select
`.astryx-lightbox__navigation > [role="status"]`. The existing assertions still
require exact gallery positions (including 2 / 4, and 3 / 6 → 4 / 6 → 1 / 6),
image selection/decoding, navigation and hook ownership; none were relaxed.
No production code changed. Node syntax checks, a static selector-consistency
check against both suites and their diagnostic, and `git diff --check` passed.
Cargo and Chrome were not run locally as instructed. The coordinator must rerun
both declared browser suites; this repair does not claim a browser pass.
