# ChatComposerDrawer port

Compared with Meta Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `packages/core/src/Chat/ChatComposerDrawer.{tsx,doc.mjs,test.tsx}`, `docs/specs/components/Chat/ChatComposerDrawer.spec.md`, and the five `.doc.mjs` and `.tsx` pairs under `packages/cli/assets/templates/blocks/components/ChatComposerDrawer/`.

## Existing contract and changes

- **01:** The existing drawer has no visual variant or size enum. It accepts arbitrary Dioxus children; the examples compose tokens, previews, and a feedback prompt.
- **02:** The existing `count: Option<u32>` gates disclosure by presence, including zero. Without it, the content stays open. With it, the default collapsed summary uses a neutral Badge and label. The fallback label now matches upstream: **Items**. Supply an explicit label such as **Attachments** to name a particular drawer.
- **03:** Existing `is_collapsed` remains authoritative when set. `on_collapsed_change` reports the requested state. In uncontrolled use, `default_is_collapsed` initializes state and defaults to `false`.
- **04:** Existing `collapsed_summary` replaces both the Badge and label without changing the disclosure's accessible name or target. The inert, accessibility-hidden summary now overlays the native button as a sibling, so caller markup cannot create invalid nested buttons in SSR. Collapsed content stays mounted but inert. Put essential actions in `ChatComposer`'s `footer_actions` or `send_actions` slots so they remain outside the inert region.

## Named examples

| Item | Showcase pattern |
| --- | --- |
| 05 · Attachments | Always-open image carousel and removable file row. Images are also removable; the example uses existing offline image fixtures in place of the upstream template artwork. |
| 06 · Collapsible | Six file tokens, an uncontrolled toggle, and a Badge whose count follows removals. |
| 07 · Feedback | Named prompt and single-select lettered options using the existing `RadioList`. The demo reports the submitted choice locally. |
| 08 · ChatComposerDrawer | Four file tokens, disclosure, and an Attach header action that restores a removed sample file. |
| 09 · With Progress | Three file tokens with a 42% context-usage meter and mention/attach actions in the header. |

A separate controlled example shows that the owner can defer the drawer's request and apply it from the composer footer even when the drawer is closed.

## Verification only — open

- `tests/chat_composer_drawer.rs`: zero-count default summary and valid disclosure association; no-count precedence; controlled/default precedence; custom summary replacement and valid button structure.
- `tests/chat_composer_drawer.browser.mjs`: Space and Enter, inert focus and accessibility-tree behavior, zero-height collapse and reduced motion, pointer hit-through on a custom summary, owner-deferred requests and persistent actions, carousel scrolling, file removal/restoration, feedback selection retention, and visible header progress during collapse.
- The coordinator will regenerate `assets/astryx.css` and run the tests. No Rust build or browser run was performed for this follow-up. The earlier checkpoint's Chrome keyboard/inertness/reduced-motion results do not verify the changed markup or examples.
- Manually compare all five arrangements against the pinned templates, including composer overlap, wrapping and scrolling at narrow widths, light/dark and RTL presentation, disclosure focus-ring visibility, and screen-reader announcements. The fixture art and native radio treatment are intentional example adaptations. Externally collapsing the drawer while focus is already inside remains a manual check.

## Closure-01 focused follow-up

Reviewed `AGENTS.md`, the recovery notes, and saved Git result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (a queue-verifier change, not a drawer
patch). Re-read the pinned drawer implementation, spec, and upstream tests at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. All four assigned behaviors already
exist; no production Rust or CSS changes were needed.

- `arbitrary_attachment_context_and_preview_children_need_no_variant_or_size`
  renders caller-owned links, contextual sections, and image/figure previews.
- `count_without_initial_state_is_expanded_and_custom_label_names_disclosure`
  asserts the expanded default and explicit label naming. Existing zero-count
  and omitted-count tests cover presence gating and the default **Items** label.
- `controlled_collapsed_wins_over_expanded_default_with_custom_summary` adds the
  reverse controlled/default precedence case and asserts exactly one custom
  summary, no default Badge/label, preserved naming, and mounted inert content.
- The existing executable `chat_composer_drawer` browser suite now asserts exact
  callback histories `[true, false]` for uncontrolled Space/Enter and
  `[false, true]` for deferred controlled pointer requests. Showcase outputs expose
  those histories without changing the reusable component. It also asserts footer
  and send actions remain in the accessibility tree and focusable while collapsed.

Local checks: standalone rustfmt (edition 2024), `node --check` for the browser
suite, JSON parsing, and `git diff --check`. Cargo and browser execution are
intentionally deferred to the coordinator. The suites are declared evidence,
not claims of passing execution. These behavioral assertions do not establish
pinned appearance parity: no reproducible upstream raster reference or image
comparison was added for this functional-only slice. Manual device testing and
spoken output are not claimed. Parent closure remains coordinator-owned.

## Closure-05 named-pattern follow-up

Reviewed `AGENTS.md`, `docs/queue-recovery.md`, and saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (queue-verifier changes only).
Fetched and read the component, component docs/spec, and all four assigned
`.tsx`/`.doc.mjs` template pairs from upstream
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Existing production behavior
already covers requirements 05–08; no production code was changed.

Extended the existing executable `chat_composer_drawer` browser suite:

- **05 Attachments:** assert no disclosure, summary, or inert content; retain the
  five decoded images, overflow, and carousel-next scroll checks. Remove both file
  tokens independently, verify the surviving token after the first removal, remove
  valley.jpg and assert four images without its alt text, then verify the drawer
  remains open with visible carousel content.
- **06 Collapsible:** compare the initial removable-token names with all six pinned
  filenames and assert initial count 6. Existing assertions remove deploy-log.txt,
  compare collapsed count with 5, and use Space/Enter to collapse/expand with exact
  callback history `[true, false]`.
- **07 Feedback:** compare associated radio labels with the three pinned letters and
  full option strings, assert no initial selection, select B then A then C, and
  assert exactly one checked radio and one info Badge. Existing collapse/reopen
  assertions preserve C and the prompt appears in the accessibility tree.
- **08 Showcase:** compare initial token names with the four pinned filenames;
  assert Attach lies outside drawer content and remains focusable while collapsed.
  Remove design-spec.pdf, assert count 3, restore it through Attach while collapsed,
  assert count 4, reopen, and compare the complete restored token set.

Local verification: `node --check tests/chat_composer_drawer.browser.mjs`, evidence
JSON parsing, and `git diff --check`. Cargo, browser execution, and the full suite
are intentionally unrun here and delegated to the coordinator. No manual device or
spoken-output checks are claimed. Existing Rust suite `chat_composer_drawer`
continues to cover count gating and expanded/collapsed rendering.

**BLOCKED — pinned appearance:** no reproducible upstream raster references for
these four patterns are available in this worktree. Completion needs captures of
the pinned React templates with their exact image assets, recorded viewport/theme,
font loading and browser settings, plus corresponding Dioxus captures and an
executable image comparison. Current local replacement artwork and RadioList
adaptation cannot establish identical template appearance. The DOM/AX assertions
above are behavioral evidence only; no visual-parity or parent-closure claim is
made. Chrome capture is prohibited in this assignment, so references were not
manufactured or replaced by self-comparisons.

## Closure-05 integration repair

The coordinator's integration run at `b255d46ad41e9eda422e135da9936a04858bc495`
passed all six focused Rust tests but stopped at the thumbnail-removal browser
selector. `Thumbnail` combines its label and alt text in the default action name:
**Remove valley.jpg — Misty valley**. The test incorrectly queried only the filename.
Corrected the selector without changing production code, added an explicit assertion
for that full action name, and now require the control to disappear together with
the image-count reduction. The pinned template and current showcase were re-read;
this is a test-contract repair, not a change to the template adaptation.

Local repair checks: Node syntax validation, evidence JSON parsing, and
`git diff --check`. Cargo and Chrome/browser execution were not run, as instructed;
the coordinator must rerun executable suite `chat_composer_drawer`. Pinned raster
comparison remains blocked on the reference captures described above.

## Closure-09 context-budget follow-up

Reviewed `AGENTS.md`, recovery notes, saved Git result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (queue-verifier changes only),
and the pinned `ChatComposerDrawer.tsx` and `ChatComposerDrawerWithProgress`
`.tsx`/`.doc.mjs` pair at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
The existing example already places a hidden-label **Context usage** ProgressBar
at 42% in `header_context`, alongside Mention/Attach header actions and three
attachment tokens. No production changes were needed.

Extended executable browser suite `chat_composer_drawer` with
`assertHeaderBudget` checks in expanded, collapsed, and reopened states:
exactly one meter; min/current/max/value text `0/42/100/42%`; associated label
**Context usage**; containment in the composer header row, outside the inert
drawer; positive layout dimensions; accessible name in the AX tree; and Mention
and Attach in the same header, accessible and focusable. The test also compares
the three token names to the pinned template before/after disclosure, the initial
count to 3, and the initial disclosure name to **Collapse Attachments**.
These are behavioral assertions, not raster comparisons.

Local verification: `node --check tests/chat_composer_drawer.browser.mjs`, JSON
parsing, and `git diff --check`. Cargo, Chrome, and executable suites were not run
as instructed; the coordinator must execute declared suite `chat_composer_drawer`.
No manual device checks, spoken output, or parent closure are claimed.

**BLOCKED — pinned appearance for 09:** reproducible raster references of the
pinned With Progress template are not available in this worktree. Required:
upstream expanded/collapsed captures with recorded viewport, theme, fonts,
browser and capture settings, matching Dioxus captures, and an executable image
comparison. The existing 7rem progress width and local action adaptations have
not been visually compared to upstream. Chrome capture is prohibited for this
assignment; DOM/AX checks cannot substitute for that prerequisite.

## Blocked items

None for the four assigned functional requirements. Exact upstream attachment
artwork is not bundled; the examples use checked-in local substitutes. Pinned
appearance verification remains open and requires reproducible upstream captures
and an executable output image comparison before any visual-parity claim.
