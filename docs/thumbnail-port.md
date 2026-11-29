# Thumbnail checkpoint

`src/thumbnail/` renders a square attachment preview with a decorative or named image, source-specific error recovery, a Skeleton before a source is available during loading, and a decorative Spinner over an uploading image. Open and Remove are separate native actions. Loading disables Open without replacing it; disabled actions retain their tab stops. The label uses the existing tooltip controller, and upload state changes use the shared polite announcer.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `Thumbnail.tsx` (Git blob `6306fa60fd78198b17ea9e73565303eee4473590`), the component spec, and all five catalog templates. Their embedded sample PNGs are saved under `tests/fixtures/thumbnail/` for offline use.

At the original checkpoint, all five standard Rust checks passed. Chrome verified offline images, failed-source recovery, focus retention when Open becomes unavailable, keyboard activation suppression, upload announcements in the DOM, and separate Open and Remove behavior. FieldStatus and showcase navigation regressions passed. The initial-load announcement policy follows the existing shared reader; startup timing parity, authored tooltip trigger and touch parity, palette contrast, published screenshots, and spoken output were not independently verified.

The follow-up enforces the component-owned `group` role (FR7/AR1), even when a caller supplies another role. Focused SSR tests verify that caller `aria-label` and `aria-labelledby` still reach the group and that a group label override does not rename Open or Remove. This is serialized markup evidence, not a browser accessibility-tree, computed-style, raster, or spoken-output check. The fine-pointer Remove hit target is still 20px in the stylesheet; the 2px extension applies only to coarse pointers.

The latest follow-up adds the upstream debug-only warning: when `src` is present without `alt`, `label`, `aria-label`, or `aria-labelledby`, the committed component warns in the console once per mount without printing prop values. The disabled preview now dims the thumbnail only once, including Remove. The source comparison also restored the state captions, Enabled/Disabled rows, Gallery instructions, and Removable empty state. The Removable caption follows the English anatomy and pinned implementation (fixed token scrim and on-dark glyph), not the template's stale APCA claim.

The migration checklist stays open. The coordinator still needs to run the Rust checks and verify the default/explicit modes and all four lifecycle states, pointer and keyboard reveal (including coarse pointer), the tooltip and accessible names, the debug-only warning and its exemptions, disabled focus/activation, and the five rendered catalog patterns against the pinned examples. Manual screen-reader output and visual/contrast evidence are also pending.

```sh
SHOWCASE_URL=http://127.0.0.1:8131 node tests/thumbnail.browser.mjs
```
