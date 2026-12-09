# Citation checkpoint

`src/citation/component.rs` renders inline source labels and superscript numbers. A valid destination produces a native `doc-noteref` link with `target="_blank"` and `rel="noopener noreferrer"`; a missing or rejected destination produces a named, nonfocusable group. Label artwork is decorative, and a supplied node takes precedence over `src`. The generated English name can be replaced through `accessible_label`.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `Citation/Citation.tsx` (`3e244b73857a32e36a2312d2dd3e37b9b165299b`), its spec (`1fc0fc559dfcec7f165eb093a040ac37adf98761`), and the three catalog templates. Rust callers use `src` for image URLs rather than the upstream string form of `icon`. Citation applies the shared navigation policy only to `url`; `src` goes to a decorative `<img>` independently. Only that component-owned image receives the source image sizing rules; caller icon nodes stay under the existing small Icon size context.

At the initial checkpoint, all five standard Rust checks passed. SSR verified component-owned roles and names, destination rejection, and decorative artwork. Chrome verified the example count, inline alignment, focusability, new-tab attributes, and names in the accessibility tree. Showcase navigation passed.

The cursor follow-up matches the pinned source for both variants: links use a pointer, links marked `aria-disabled="true"` use the default cursor, and inert references receive neither Citation cursor rule. This is styling only; `aria-disabled` does not block native navigation. The supplied source and spec were compared byte-for-byte with the pinned revision. Focused tests cover the bundled cursor rules and verify that both variants retain safe native link attributes when marked `aria-disabled`.

## Template and style follow-up

Compared with the pinned component, navigation utility, English docs and all three template implementations. The label now transitions border color alongside background and text color; the number transitions background only. The showcase uses body Text paragraphs with spacing step 4 for Inline Text, separate variant rows (wrapping labels) with supporting Text for Showcase, and a wrapping attribution footer for Source List. The three templates retain their 3/6/4 citations, including absent artwork and absent destinations. Local lettermarks replace remote favicons: TypeScript uses an offline image `src`, while the other marks are caller icon nodes.

The pre-existing translation-provider and FR5 caller-role and ARIA-label passthrough notes are outside this follow-up.

## Agent-10 checklist follow-up

Compared the integrated port and saved Citation branch with the pinned component, English docs, shared navigation utility, and the three template implementations and metadata. No Citation rendering or CSS changes were needed. The existing examples now use the exact catalog display names.

### Verification-only (checklist remains open)

| Items | Existing implementation and coverage |
| --- | --- |
| Citation:01–02 | Default title chip and explicit numeric badge; the reference index supplies visible badge text and contributes to the accessible name, independently of the variant. SSR assertions cover default label text, artwork absence, image fallback, and node precedence. |
| Citation:03 | The existing shared navigation check selects a native link or visible inert span; SSR covers accepted relative URLs, missing/empty destinations, and rejected schemes in both variants. A rejected destination does not suppress a separate decorative image resource. |
| Citation:04–06 | The three existing templates retain the pinned paragraph structure, label/number combinations, and icon-bearing attribution footer. Browser assertions cover their names, composition, wrapping configuration, offline image loading, keyboard traversal past an inert reference, and accessible names. |

The coordinator still needs to run the SSR and browser assertions. Actual new-tab activation, published visual comparison, and manual assistive-technology checks were not performed in this queue.

### Closure-05 follow-up (Citation:05–06)

Re-read the pinned `CitationShowcase.doc.mjs`, `CitationSourceList.doc.mjs`, their TSX templates, and `Citation.tsx` at `476a3153417dbf75c565f7df05b0784e94ddd59e`. Reviewed recovery notes and saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`; that result changes only the Stack Toast verifier target, not Citation. Existing production behavior meets the template composition requirements, so production code and styles remain unchanged.

`citation_closure` renders the real showcase through SSR: `showcase_preserves_both_variant_rows_and_optional_links_and_icons` asserts the six references, variant/link/icon counts, row captions and accessible names; `source_footer_preserves_ordered_attribution_and_decorative_icons` asserts ordered attribution, exact URLs, decorative artwork and safe new-tab attributes. Extended `citation.browser` compares exact ordered visible text, accessible names, hrefs and decorative icon states in the two assigned templates, plus the Sources caption. Existing template count, wrapping, image loading and keyboard assertions remain.

Local verification: standalone rustfmt and `node --check tests/citation.browser.mjs` only. Cargo and Chrome were not run, as instructed; coordinator must execute `citation`, `citation_closure`, and `citation.browser` and shared checks.

### Blocked items

Pinned visual parity for Citation:05–06 remains BLOCKED. The offline GH/R/TS/MDN artwork differs from the upstream remote favicon set. Required prerequisite: reproducible pinned upstream captures (recorded theme, fonts, viewport, browser and offline original favicon assets) and an executable pixel comparison against matching Rust captures. Current DOM/SSR assertions are behavioral evidence, not visual parity. No manual device checks or spoken-output claims are made. Earlier verification-only notes do not close this visual prerequisite.
