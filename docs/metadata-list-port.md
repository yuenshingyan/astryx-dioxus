# MetadataList checkpoint

`src/metadata_list/component.rs` owns the native description list, optional title, column layout, and Show more/less button. Its private context controls item stacking and resets at a layer boundary. Horizontal orientation ignores vertical column, label, and collapse settings. Visible items retain their identity when the list expands or collapses; the button keeps keyboard focus and points to the list with `aria-controls`.

The disclosure counts item components, including conditional items and keyed loops. Following the pinned disclosure behavior (FR4), adding or removing `max_num_of_items` on a vertical list updates the visible prefix without remounting entries that remain visible. The same keyed entries are used with and without the limit. The native toggle and `MetadataListItem` markup are unchanged. Caller-authored static RSX fragments containing multiple roots are preserved as a group rather than split. Fixed column counts use a nonzero integer, and callers can localize both disclosure labels.

Compared `MetadataList.tsx`, `MetadataList.doc.mjs`, `MetadataListItem.tsx`, and all five catalog templates against Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`. The existing column and label defaults, runtime track styles, disclosure behavior, and native term/definition markup follow the pinned implementation for supported inputs. As at the pin, fixed counts above one take precedence over a custom label width, and horizontal mode ignores both. Rust fixed column counts preserve the existing positive-integer API. The title is rendered outside the `<dl>` without a generated heading or accessible name. The documented children are `MetadataListItem` elements, including conditionals and keyed loops.

All five showcase examples were already present and match the pinned headings and row contents by source inspection. Multi-Column uses real `Token` components (`component`, `xds`) in an `HStack` with the source's one-step gap, within the `Tags` definition. No component, CSS, or showcase changes were needed for this pass.

At the initial checkpoint, all five standard Rust checks passed. Chrome verified keyboard disclosure, focus retention, item identity, horizontal and stacked markup, and the existing item, Layout, and showcase navigation suites. The existing Rust regression test covers mount retention as the limit changes.

## Verification only

- `MetadataList:01–05`: added SSR assertions for default and fixed columns, runtime label widths, horizontal overrides, and title semantics. Existing tests cover disclosure thresholds and mount retention. Browser coverage checks actual wrapping and the accessibility tree's unnamed description lists, terms, and definitions.
- `MetadataList:06–10`: browser coverage checks the five headings and row contents against the pin, including the real tokens in the `Tags` definition. Rendered visual comparison (including the token gap), live-limit focus, cross-browser behavior, and manual assistive-technology announcements still need verification.
- No Rust build, browser test, or asset regeneration was run for this pass. The checklist remains open.

## API limitation

Dioxus defaults omitted RSX children to empty and does not enforce their component type. `MetadataListItem` children remain a documented contract, as in the upstream `ReactNode` slot; strict enforcement is blocked on approval of a breaking API change that would need to preserve conditionals and keyed loops.

```sh
SHOWCASE_URL=http://127.0.0.1:8135 node tests/metadata_list.browser.mjs
```
