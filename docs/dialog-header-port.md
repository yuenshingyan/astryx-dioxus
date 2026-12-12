# DialogHeader checkpoint

`src/dialog/dialog_header.rs` composes LayoutHeader, a native level-two Heading, optional subtitle and action slots, and an optional ghost close button. The title can be referenced by `title_id` and receives mount focus unless `is_inline` is set. The close button requests `false`; the enclosing dialog owns visibility and dismissal. End-slot compensation uses logical edges and defaults to both axes when the close button is present.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `Dialog/DialogHeader.tsx` (`71670ee08eb74fb70bad676edde593c923578cf4`), its spec (`083f1ba305c9e53c357c3dc2c16bd23f2f9efdf6`), and both catalog templates. The showcase adapts the templates with inline Layouts and demonstrates explicit title naming in a separate probe. Parent Dialog context, autofocus after `showModal()`, modal focus return, and translation-provider integration remain pending; callers can supply a localized close label.

In the initial port, all five standard Rust checks passed. SSR verified native heading markup, title ID, and inline focus opt-out. Chrome verified inline focus suppression, title focus on mount, the caller-linked dialog name in the accessibility tree, and the close action. DrawerHeader, LayoutHeader, and showcase navigation regressions passed. That probe used a caller-labelled `role="dialog"`, not native modal integration. Published visual parity and manual assistive technology were not verified.

## Follow-up verification

The local TSX and spec match the Git blob hashes above. The pinned source uses
LayoutHeader for the outer inset and divider default; there is no separate
DialogHeader `true` default. The port retains that delegation. The existing end
slot uses fixed `--spacing-2` negative margins on the selected logical edges,
not a second Layout inset. DialogHeader now also uses the source's
`--spacing-0` title/subtitle gap, which is zero in the default tokens.

The close action still delegates to Button and requests `false` without owning
visibility. A whitespace-only `close_label` now falls back to `Close` for the
button and tooltip; explicit nonblank labels are preserved. The new focused
regressions cover SSR name attributes, decorative glyph, non-submit type, inline
subtitle links, trailing slot order and compensation selection. All four focused
SSR tests passed via the serialized Cargo slot after an earlier disk-space
failure. Formatting and bundle verification passed.

SSR attributes are not a live DOM/AX check and do not verify delivery of the
close callback or native pointer and keyboard activation. The logical CSS
declarations were compared by inspection; computed inset and hit geometry
(including RTL) were not measured.
No raster comparison or spoken screen-reader check ran. Parent-owned naming and
focus integration, automatic catalog localization, and the remaining examples
and template comparisons still gate completion. No checklist item was closed.

## DialogHeader-closure-05: inline documentation recipes

Reviewed recovery notes and saved Git result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` before editing. That commit changes
Stack Toast queue verification, not DialogHeader; it contains no header recipe
patch to recover. Downloaded the pinned `Dialog/DialogHeader.tsx` and
`Dialog/DialogHeader.doc.mjs` again at
`476a3153417dbf75c565f7df05b0784e94ddd59e`; the component still hashes to
`71670ee08eb74fb70bad676edde593c923578cf4`. The English inline examples supply
the exact text, fragment destination, chevronLeft/small icon and neutral Badge
label used here.

The existing production component already handles requirements 05–08. No
production Rust or CSS changes were needed. The showcase now adds four explicit
inline recipes alongside its existing two template previews and focus probe:

- **05 Basic:** Delete file? / This action cannot be undone.; no callback.
- **06 With close button:** Settings; records each requested boolean without
  removing the header, exposing caller-owned close behavior for testing.
- **07 With a link in the subtitle:** Share conversation; preserves the full
  sentence and `#sharing-policy` link.
- **08 With start and end content:** Notifications; decorative small
  chevronLeft before the title and Badge 3 after it, without close compensation.

`dialog_header_closure` Rust tests assert each recipe's SSR contract (native
heading, absent autofocus, no unwanted close control, named non-submit close,
policy fragment/sentence, and chevron/title/Badge ordering). The matching browser
suite checks the mounted recipes, no inline focus stealing, exact icon path and
Badge label, native link activation, and one `false` close request per pointer,
Enter and Space activation while the header remains mounted. The existing
`dialog_header` browser suite now expects all six inline headings. Neither SSR
nor these DOM/input assertions establishes visual parity.

Validation for this assignment: focused rustfmt, Node syntax checks, and
`git diff --check` only. Cargo, Chrome, and runtime suites were deliberately not
run per assignment; the coordinator must run `dialog_header` and
`dialog_header_closure` Rust/browser suites.

**BLOCKED — pinned appearance for 05–08:** no reproducible upstream raster
captures for these four inline recipes are present. Required prerequisite:
reference captures rendered from the pinned React implementation, with recorded
viewport, device scale, theme/tokens, Figtree font and renderer version, and an
approved location for those reference assets (the current allowlist contains no
reference-image directory). Then add and execute an actual output-image
comparison against the Dioxus recipes. No self-generated Dioxus baseline, DOM
comparison, manual device check, or spoken-output claim substitutes for that
comparison. Parent closure remains with the coordinator.

### Integration keyboard-input repair

Checkpoint `3dce93d55cdd45f4eb403ce79e6e3201cee01b66` passed both four-test
Rust suites and the existing `dialog_header` browser suite. The closure browser
passed content/slot checks and pointer close activation, then timed out waiting
for Enter to produce request 2. Its CDP keyDown omitted character text. The
repair supplies `\r` for Enter and a space for Space, including the policy-link
Enter event, matching the existing Button/browser input pattern. It also brings
the target to the foreground and asserts the intended control is active before
each keyboard activation. Exact callback counts and false-value assertions are
retained; no retries or synthetic DOM click replacement were added.

No production code changed. Node syntax checking, JSON parsing, and
`git diff --check` passed locally. Cargo and Chrome were not run, as instructed;
coordinator execution is still required to confirm the repaired browser suite.
The pinned-reference appearance blocker above remains unchanged.

## DialogHeader-closure-09: catalog templates (09–10)

Read AGENTS, these port notes, Dialog port notes and queue recovery before editing;
reviewed `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verification
only; no DialogHeader patch to recover). Downloaded and inspected DialogHeader.tsx,
DialogHeaderBasic.tsx/.doc.mjs and DialogHeaderShowcase.tsx/.doc.mjs directly from
upstream `476a3153417dbf75c565f7df05b0784e94ddd59e`.

Production header behavior already exists and was left unchanged. Corrected the
existing two showcase previews to compose the pinned inline Dialog → Layout →
header/content slots, with secondary body Text and, for Showcase, a muted Card.
Both retain their exact title/subtitle, no-op close callbacks and inline focus
suppression. The Showcase template itself does not populate optional start/end
slots; those are covered by the separate Notifications recipe.

`catalog_templates_compose_inline_dialog_layout_header_and_secondary_body` in
`dialog_header_closure` renders the actual showcase module and asserts wrapper /
header / content order, exact copy, native h2, one named non-submit close button,
no autofocus, secondary body text and muted-card presence only for Showcase.
The existing executable `dialog_header_closure` browser suite now asserts the
mounted inline wrappers, title/subtitle, focus suppression, close attributes,
header-before-body order, body Text color, Card variant, and persistence after
the templates' no-op close callbacks. These are not raster comparisons.

Local checks: focused rustfmt, `node --check tests/dialog_header_closure.browser.mjs`,
JSON parsing, and `git diff --check`. Cargo and Chrome/runtime suites were not run
by instruction; coordinator must run `dialog_header` and `dialog_header_closure`
Rust/browser suites. No manual device or spoken-output claim is made.

**BLOCKED — pinned appearance for 09–10:** the repository has no reproducible
upstream raster references for these two templates. The prerequisite is captures
of both pinned React templates with recorded viewport, device scale, theme/tokens,
Figtree font and renderer version, placed in the now-allowed
`tests/fixtures/dialog-header-closure/`, followed by an actual output-image
comparison test against the Dioxus renders. No self-generated baseline or DOM
check proves parity. Parent closure remains with the coordinator.
