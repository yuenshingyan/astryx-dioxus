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
