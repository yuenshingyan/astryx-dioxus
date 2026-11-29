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

## Blocked items

None for implementation in the assigned paths. Exact upstream attachment artwork is not bundled; the examples use checked-in local substitutes.
