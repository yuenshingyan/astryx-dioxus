# Citation checkpoint

`src/citation/component.rs` renders inline source labels and superscript numbers. A valid destination produces a native `doc-noteref` link with `target="_blank"` and `rel="noopener noreferrer"`; a missing or rejected destination produces a named, nonfocusable group. Label artwork is decorative, and a supplied node takes precedence over `src`. The generated English name can be replaced through `accessible_label`.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `Citation/Citation.tsx` (`3e244b73857a32e36a2312d2dd3e37b9b165299b`), its spec (`1fc0fc559dfcec7f165eb093a040ac37adf98761`), and the three catalog templates. Rust callers use `src` for image URLs rather than the upstream string form of `icon`. Citation applies the shared navigation policy only to `url`; `src` goes to a decorative `<img>` independently. Only that component-owned image receives the source image sizing rules; caller icon nodes stay under the existing small Icon size context.

At the initial checkpoint, all five standard Rust checks passed. SSR verified component-owned roles and names, destination rejection, and decorative artwork. Chrome verified the example count, inline alignment, focusability, new-tab attributes, and names in the accessibility tree. Showcase navigation passed.

The cursor follow-up matches the pinned source for both variants: links use a pointer, links marked `aria-disabled="true"` use the default cursor, and inert references receive neither Citation cursor rule. This is styling only; `aria-disabled` does not block native navigation. The supplied source and spec were compared byte-for-byte with the pinned revision. Focused tests cover the bundled cursor rules and verify that both variants retain safe native link attributes when marked `aria-disabled`.

## Template and style follow-up

Compared with the pinned component, navigation utility, English docs and all three template implementations. The label now transitions border color alongside background and text color; the number transitions background only. The showcase uses body Text paragraphs with spacing step 4 for Inline Text, separate variant rows (wrapping labels) with supporting Text for Showcase, and a wrapping attribution footer for Source List. The three templates retain their 3/6/4 citations, including absent artwork and absent destinations. Local lettermarks replace remote favicons: TypeScript uses an offline image `src`, while the other marks are caller icon nodes.

The migration checklist remains open for runtime verification: rerun SSR for linked/rejected destinations, names and roles, and check image sizing and node precedence; rerun browser checks for paragraph flow, variant and footer wrapping, keyboard/AX semantics and actual new-tab navigation. Published visual comparison and manual assistive-technology verification remain open. The pre-existing translation-provider and FR5 caller-role and ARIA-label passthrough gaps are outside this follow-up.
