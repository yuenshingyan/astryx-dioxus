# Thumbnail checkpoint

`src/thumbnail/` renders a square attachment preview with a decorative or named image, source-specific error recovery, a Skeleton before a source is available during loading, and a decorative Spinner over an uploading image. Open and Remove are separate native actions. Loading disables Open without replacing it; disabled actions retain their tab stops. The label uses the existing tooltip controller, and upload state changes use the shared polite announcer.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `Thumbnail.tsx` (Git blob `6306fa60fd78198b17ea9e73565303eee4473590`), the component spec, and all five catalog templates. Their embedded sample PNGs are saved under `tests/fixtures/thumbnail/` for offline use.

At the original checkpoint, all five standard Rust checks passed. Chrome verified offline images, failed-source recovery, focus retention when Open becomes unavailable, keyboard activation suppression, upload announcements in the DOM, and separate Open and Remove behavior. FieldStatus and showcase navigation regressions passed. The initial-load announcement policy follows the existing shared reader; startup timing parity, authored tooltip trigger and touch parity, palette contrast, published screenshots, and spoken output were not independently verified.

The follow-up enforces the component-owned `group` role (FR7/AR1), even when a caller supplies another role. Focused SSR tests verify that caller `aria-label` and `aria-labelledby` still reach the group and that a group label override does not rename Open or Remove. This is serialized markup evidence, not a browser accessibility-tree, computed-style, raster, or spoken-output check. The fine-pointer Remove hit target is still 20px in the stylesheet; the 2px extension applies only to coarse pointers.

The latest follow-up adds the upstream debug-only warning: when `src` is present without `alt`, `label`, `aria-label`, or `aria-labelledby`, the committed component warns in the console once per mount without printing prop values. The disabled preview now dims the thumbnail only once, including Remove. The source comparison also restored the state captions, Enabled/Disabled rows, Gallery instructions, and Removable empty state. The Removable caption follows the English anatomy and pinned implementation (fixed token scrim and on-dark glyph), not the template's stale APCA claim.

## Checklist handoff

- **Existing behavior (Thumbnail:01–05):** Compared the saved port with the pinned `Thumbnail.tsx` and English anatomy. Defaults, loading artwork, optional separate actions, hover/focus/coarse reveal, tooltips, decorative image markup, warning guard, and disabled activation guards were already present; none were reimplemented.
- **Existing catalog patterns (Thumbnail:06–10):** Compared all five metadata files and templates. The showcase retains the standalone labeled image, Enabled and Disabled rows, Gallery selection and dismissal, Removable empty state, and four captioned States. The standalone example uses the catalog title “Thumbnail”; stable IDs make it, Disabled, and States directly testable. Removable uses the fixed scrim and on-dark glyph, not APCA. Separate opt-in examples below the catalog exercise warning exemptions and changes to action availability.
- **Verification-only, pending coordinator:** `tests/thumbnail.rs` covers modes and lifecycle markup. `tests/thumbnail.browser.mjs` exercises lifecycle, hover/focus/coarse reveal, hover overlay and tooltip, disabled tab stops/activation and accessibility-tree properties, warning count and exemptions, and the five catalog patterns. Run against both debug and release showcases to verify the warning boundary. The new Rust and browser assertions were not run in the queue worktree; only formatting, JS syntax, fixture comparison, and whitespace checks were run. The coordinator owns shared checks and stylesheet regeneration; the checklist remains open.
- **Blocked items:** No implementation blocker. Manual screen-reader output and visual/contrast comparison were not performed in this browser-free assignment; Chrome assertions are not a substitute for either.

```sh
SHOWCASE_URL=http://127.0.0.1:8131 node tests/thumbnail.browser.mjs
```

## Thumbnail-closure-01 evidence

Reviewed `AGENTS.md`, this port record, the saved tree at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, and `docs/queue-recovery.md`
before extending tests. Re-read the pinned `Thumbnail.tsx` and component spec
from the recovered upstream tree at `476a3153417dbf75c565f7df05b0784e94ddd59e`;
the local TSX Git blob matches `6306fa60fd78198b17ea9e73565303eee4473590`.
All assigned behavior already exists; production code and CSS are unchanged.

`thumbnail_closure` adds assertions for omitted versus explicit false flags,
all eight source/loading/disabled combinations (artwork and independent action
availability), both removal modes without a callback, and alt-only group/action
names with an exposed image. Existing `thumbnail` assertions cover explicit
hover/always modes, decorative image attributes, separate disabled actions,
and placeholder/skeleton/upload markup. The existing browser suite additionally
checks the remove slot's top-right placement and close glyph, plus a nontransparent
upload scrim containing a decorative spinner over the retained image. Its existing
hover/focus/coarse-pointer reveal, tooltip text, names, and warning-count assertions
remain in place. Warning coverage requires coordinator execution against both
debug and release builds. These are DOM, computed-style, and interaction assertions,
not raster comparisons or spoken-output evidence.

Local `rustfmt --edition 2024 tests/thumbnail_closure.rs`, Node syntax check, JSON
parse, and whitespace checks passed. Cargo, Chrome, background services, manual
device checks, and spoken-output checks were not run. Coordinator suites:
`cargo test --locked --test thumbnail --test thumbnail_closure` and
`SHOWCASE_URL=http://127.0.0.1:8131 node tests/thumbnail.browser.mjs`.

**BLOCKED for pinned appearance (Thumbnail:02–03):** reproducible reference
captures from the pinned upstream states, recording browser/version, viewport,
DPR, theme, fonts, animation timing and hover/focus/pointer state, plus an
executable comparison against corresponding Rust captures are missing. No
visual parity is claimed. Parent closure remains with the coordinator.

### Thumbnail-closure-01 integration repair: suite identifier

The coordinator's verifier at `821a88ccea3f9e266457daf6db67c4b49dcacf16`
rejected `thumbnail.browser` as an unknown browser suite. The closure-01 evidence
now declares `thumbnail`: the verifier appends `.browser.mjs` to resolve the
tracked executable `tests/thumbnail.browser.mjs`. No production or test assertions
changed. Staged closure-evidence selection with `--list` passed locally; Cargo
and Chrome were not run. The pinned-appearance prerequisites above remain open.

### Thumbnail-closure-01 integration repair: SSR runtime

The coordinator's check at `e3efe322ceddd945e290223235459abda42876ac`
reported runtime panics in the three closure tests that construct callback props.
`thumbnail_closure` now creates every test element inside a
`VirtualDom::new_with_props` render function, rebuilds the DOM, then serializes
with `dioxus_ssr::render`. The source/loading/disabled tuple is passed as props
so each matrix case still asserts its original state. All four test names and
all observable markup assertions are retained; production code is unchanged.

Rechecked the recovered upstream TSX blob against the pinned blob ID and reviewed
the saved Git result and recovery notes. Local rustfmt, whitespace checks, and
evidence JSON parsing passed. Cargo and Chrome were not run, per assignment;
the coordinator must rerun `thumbnail` and `thumbnail_closure`. The pinned
appearance blocker above remains unchanged.

## Thumbnail-closure-05 evidence

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
and `docs/queue-recovery.md` before making changes. The saved tip is a Stack
verifier repair, not a new Thumbnail implementation. Re-read the pinned core
`Thumbnail.tsx`, component spec, and the Showcase, Disabled, and Gallery TSX
and metadata at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
Existing production behavior and examples were retained without modification.
All six embedded PNG occurrences in these three templates match the offline
fixtures byte-for-byte (one Showcase, one Disabled, four Gallery).

`tests/thumbnail.rs::decorative_image_and_separate_disabled_actions` already
asserts two separate named, ARIA-disabled native buttons without native
`disabled`. `tests/thumbnail.browser.mjs` already checks sequential Tab focus,
AX button names and disabled properties, Enter/Space and synthetic-click
suppression against Open/Remove counters. The follow-up additionally asserts
`disabled === false` and `tabIndex === 0` for both controls. AX disabled
properties are machine-readable availability evidence, not spoken-output proof.

The browser suite now explicitly compares the standalone title, group name,
non-inline label, and absence of actions; the Disabled title, four named
image/placeholder previews, action counts/names and enabled/half opacity; and
the Gallery title, instructions, all four image alternatives and group/action
names. It opens every Gallery attachment with a trusted pointer click, compares each selected
label, clicks Remove on the first attachment while another is selected,
and verifies both the remaining image order and unchanged selection. Existing
standalone tooltip assertions check the displayed filename.

Local checks: `node --check tests/thumbnail.browser.mjs`, embedded-PNG byte
comparisons, and `git diff --check` passed. No Cargo, Chrome, background service,
manual device check, or screen-reader session was run. The executable `thumbnail`
Rust and browser suites are declared for coordinator execution.

### Integration repair: keyboard input payload

The coordinator's check against `fd6fd16efcb058aad03e51d418daf8e25d1e1dba`
passed all six `thumbnail` Rust tests, then timed out at the first enabled
Open Enter activation (`thumbnail-opens === '1'`). The browser helper sent
key codes without character text. It now sends `text: '\r'` for Enter and
`text: ' '` for Space on keyDown, matching native CDP keyboard input used by
other suites, with no text on keyUp or Tab. This repairs the input driver;
production handlers and all enabled/disabled counter assertions remain intact.
Node syntax and an extracted-helper payload assertion passed locally. Cargo,
Chrome, and the full browser suite were not run; coordinator rerun is required.

### Integration repair: Gallery click coverage

The coordinator's log for `2b39cb02e364be0d8fb7d5214247731f559d11ee`
reports six passing Rust tests and a timeout waiting for the first Gallery
selection after Enter. The log does not establish the cause of that keyboard
failure. Gallery's assigned contract is clickable labeled attachments; the
suite now uses CDP `mousePressed`/`mouseReleased` with the left button and
`clickCount: 1` at each scrolled control's center. It retains exact selected-label
comparisons for every attachment and the removal/order/unchanged-selection
assertions. This is not a retry or a fallback to synthetic `.click()`.
Disabled Open/Remove Tab, AX, Enter, Space, synthetic-click and unchanged-counter
checks remain intact, as does the earlier enabled Open Enter check.
No production code changed. Local Node syntax, extracted pointer-helper payload
assertions, evidence JSON parsing, and whitespace checks passed. Cargo and Chrome
were not run; the coordinator must rerun the executable browser suite. No claim
is made that Gallery keyboard activation has been independently verified.

**BLOCKED for pinned appearance (Thumbnail:06–08):** no reproducible raster
reference captures of the pinned Showcase, Disabled, and Gallery patterns,
with recorded browser, viewport, DPR, theme, font readiness, and interaction
state, are available in this assignment. Those captures and an executable
comparison against matching Rust-rendered captures are prerequisites to visual
closure. Matching PNG assets, DOM assertions, and opacity checks do not establish
visual parity. No visual comparison is claimed; parent closure remains with
the coordinator.

## Thumbnail-closure-09 evidence

Reviewed `AGENTS.md`, the saved Git tree at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, and `docs/queue-recovery.md`
before extending the existing executable `thumbnail` browser suite. Re-read
pinned core/spec and Removable/States metadata and TSX at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. All six downloaded files match
the pinned tree's Git blob IDs. Removable TSX is
`62e5047deeb35e8839d7a4cf4d35149469b473b9`; States TSX is
`906bd663a0fb87db5706fb1f20dce6913e4ca852`. All five embedded PNG
occurrences match existing offline fixtures byte-for-byte. Production code,
showcase, CSS, and generated styles remain unchanged.

- **Thumbnail:09:** Existing previews already remove independently and show
  the empty state. Added exact heading/caption, ordered group/image/action
  names, one Remove per image, always-visible mode, and absence-of-Open
  assertions. Computed paint is compared against resolved `--color-overlay`
  and `--color-on-dark` tokens, not merely against the other buttons. Trusted
  pointer clicks remove a middle item first, then compare remaining image
  order after each removal and the final `All removed.` text. The pinned
  metadata and template comments still mention APCA; the core and English
  contract specify fixed scrim/on-dark paint. No APCA prop/mode was added.
- **Thumbnail:10:** Existing four-state artwork matrix remains. Added exact
  heading, lifecycle text, ordered captions, names, image alternatives and
  no-action assertions; both images must decode, Uploading and Loaded must
  share their source, and the upload overlay must be hidden with no exposed
  progressbar. Existing `thumbnail` SSR tests assert placeholder/skeleton
  exclusivity and retained named uploading image/decorative spinner;
  `thumbnail_closure` covers the source/loading/disabled matrix.

Local Node syntax, pinned blob checks, PNG byte comparisons, JSON parsing, and
whitespace checks passed. Cargo, Chrome, services, manual device checks, and
spoken-output checks were not run. Coordinator executable suites:
`cargo test --locked --test thumbnail --test thumbnail_closure` and
`SHOWCASE_URL=http://127.0.0.1:8131 node tests/thumbnail.browser.mjs`.
The added browser assertions await coordinator execution.

**BLOCKED for pinned appearance (Thumbnail:09–10):** reproducible reference
captures of pinned Removable and all four States, recording browser/version,
viewport, DPR, theme, font readiness, animation timing and interaction state,
and an executable raster comparison against matching Rust captures are missing.
Asset equality and DOM/computed-paint assertions are not visual parity evidence.
No visual closure is claimed; parent closure remains with the coordinator.
