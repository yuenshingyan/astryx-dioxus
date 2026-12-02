# CommandPaletteEmpty port notes

Compared Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `packages/core/src/CommandPalette/{CommandPaletteEmpty.tsx,CommandPaletteEmpty.doc.mjs,CommandPaletteEmpty.test.tsx,CommandPalette.tsx}`, `docs/specs/components/CommandPalette/CommandPaletteEmpty.spec.md`, and both `packages/cli/assets/templates/blocks/components/CommandPaletteEmpty/` template documents and implementations. Reviewed saved commit `bb1b524` and reused its parent-owned rendered-text announcement approach without replacing the results surface already in the base.

## Implemented

- **01:** The local palette accepts separate rich `empty_bootstrap_text` and `empty_search_text` content. The defaults remain `Type to search` and `No results`, and `empty_label` is still the plain-text search fallback. The palette announces rendered no-match text through the shared polite channel; bootstrap guidance and the visible empty surface own no live semantics.
- **02:** `CommandPaletteEmpty — Basic` uses an open inline palette with an empty local source and supporting Text. Its bootstrap copy extends the pinned message with the next step: add a command. Typing demonstrates the separate search message.
- **03:** `CommandPaletteEmpty` uses a second open inline palette with an empty local source and the pinned `No commands available yet` Text message.

## Existing behavior / verification only

- **01:** The standalone surface already accepts caller children without a variant, role, or focus stop. Its centering, supporting typography, secondary color, and wrapping are unchanged. The parent already renders an empty surface for both branches and drops listbox semantics and combobox references when there are no options.
- SSR assertions cover standalone caller content and root attributes, both named examples, and the default bootstrap without listbox or live semantics. Browser assertions cover 320 CSS px wrapping and AX text, inline bootstrap → rich no-match → bootstrap, polite publication, and modal results → empty → results with focus and listbox linkage. Browser and Rust verification and bundle regeneration are deferred to the coordinator. Published full-palette visual comparison, theme contrast audit, and manual screen-reader checks remain open.

## Closure evidence for 01–03

The `f8e2af308` snapshot already includes the empty-state work from `65762ea6`; its tip changes only the Stack Toast verifier. `docs/queue-recovery.md` does not list a newer saved CommandPaletteEmpty recovery. No production or showcase changes were needed.

`tests/command_palette_empty_closure.browser.mjs` captures the mounted Rust Empty surface and the independent pinned-source HTML/CSS replay in `tests/fixtures/command-palette-empty-closure/reference.html`. The test uses the bundled Figtree face, a 16 px root, a 320 px stage, and Neutral surface colors at DPR 1. In light and dark it requires matching surface dimensions, a nonblank reference, and exact decoded RGBA equality for the Basic message, Showcase message, and typed no-match message. The Basic case compares both the actual extended guidance against source styles with the same caller copy and a test-only clone with the literal upstream copy. The no-match case similarly uses the example's caller copy. This compares the Empty surface, not the entire palette or a published site capture. The first coordinator run failed at the light no-match reference's nonblank assertion. The repair blurs the search field after the no-match state appears, resets page scroll before every capture, and checks that the viewport origin matches the fixed capture clip. The nonblank and exact RGBA assertions are unchanged; the browser rerun is deferred to the coordinator.

## Blocked parity

- Async bootstrap/search and the silent pending placeholder require the separately owned source-backed palette integration saved at `0109c0f`. Its shared integration files outside this assignment are `src/lib.rs`, `src/typeahead/base_typeahead.rs`, `src/typeahead/base_typeahead/search.rs`, `src/typeahead/mod.rs`, and `src/typeahead/types.rs`.
- Consecutive settled queries with identical rendered text are deduplicated by the shared hook. Matching upstream's per-query reannouncement would require a query identity input in `src/hooks/use_announce_rendered_text/mod.rs` and `src/hooks/use_announce_rendered_text/use_announce_rendered_text.js`, outside this assignment.

The checklist remains open.
