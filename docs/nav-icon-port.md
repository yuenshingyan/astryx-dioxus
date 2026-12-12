# NavIcon implementation and verification

`src/nav_icon/component.rs` renders one `span.astryx-nav-icon` with a centered, caller-owned glyph. The base layer uses `--size-element-md` for both dimensions, `--color-accent` for the circle, and `--color-on-accent` for inherited foreground. The root does not shrink. NavIcon supplies no role, name, focus stop, or navigation behavior. Keep redundant artwork decorative next to heading text; in a logo-only link, give the artwork a meaningful name or name the link yourself.

The native Rust adapters for upstream `className`/`xstyle` and `ref` are `class`/`style` and `onmounted` via `attributes`. Textual raw `class` and `style` attributes append to their dedicated props on the same root, with raw declarations last. This avoids duplicate HTML attributes and replacing the canonical target in the DOM. Other native attributes and listeners still go on the span. The shared cascade and the headings' padding, link policy, and semantics remain with their owners.

## Pinned source comparison

At `476a3153417dbf75c565f7df05b0784e94ddd59e`, the Git blob hashes matched the supplied tree for `NavIcon.tsx` (`44ffb9e723495fa0d78377ebbef3847f266783b3`), the spec (`f7afeb7e8e42478dbb51825642a827b31199f698`), English API docs and tests, core tokens, and both templates (TSX and metadata):

| Template | TSX blob | Arrangement |
| --- | --- | --- |
| `NavIconBasic` | `7f84af2fd9a6e8aafb6c430585812cba5e2aac57` | Search, Calendar |
| `NavIconShowcase` | `7f299ea73b1dcba0e5450164f0723995dbec7280` | Search, Calendar, Wrench |

Both rows use `HStack` gap 4 and centered cross alignment. The templates select semantic Icon names, so the Neutral showcase uses the three offline Lucide glyphs selected by the hash-checked Neutral registry (`0a1fd9830d30f6ae6e8f3241e3bc84995fdc0b86`), not the generic core fallback shapes. The glyphs and stroke defaults were read from the `lucide-react` 1.67.0 tarball verified against the pinned lockfile's SHA-512. No Icon registry API or runtime dependency was added. The separate heading fixtures are not part of either named template.

## Evidence and integrator handoff

### Verification only

- **NavIcon:02 (pinned hosts):** The display-only component and both heading fixtures already exist. The SideNavHeading fixture uses decorative artwork next to the link text; the logo-only TopNavHeading fixture uses named artwork to name the link. Neither mark owns navigation.
- **NavIcon:03 / NavIcon:04:** Both named rows already match the source arrangement. No component, CSS, or showcase changes were needed.
- **Historical evidence:** The saved Git tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` already contains the current component, showcase, and earlier tests; no patch needed recovery. All five `tests/nav_icon.rs` tests passed and the native showcase test target compiled during the earlier port. The tests cover forwarded attributes, semantic transparency, class/style composition, mount-listener placement, and decorative and meaningful TopNavHeading artwork. The saved overnight log `nav_icon.chrome.log` also reports a pass on integration head `017cc1c83c8a7b35777a8983ead76a3e08750136` with the current Neutral glyphs. This is not a pass for the updated suite or current integration head.
- **Coordinator rerun:** `nav_icon.browser.mjs` checks both rows’ titles, glyph order and decorative status, 32px circles with centered 20px glyphs and 16px gaps, light/dark token paint, the mounted `SPAN`, and caller class/inline style precedence. For each heading it checks that the native link contains one non-interactive span and that its 20px glyph is centered. It also checks heading-owned padding and `aria-current`, computed link names from text versus artwork, that all seven marks reject programmatic focus, and that Tab/Enter operate on the native links. No browser or Cargo suite was run for this handoff.
- **Limits:** Browser accessibility-tree checks do not verify spoken output. Manual screen-reader/device checks and comparison to the published catalog were not performed.

### Reproducible pin captures

[`neutral-reference.html`](../tests/fixtures/nav-icon-closure/neutral-reference.html) is a static replay of the two named rows at the pin, not a live React build or a published catalog snapshot. It uses the templates' glyph order, `NavIcon.tsx`'s flex/circle rules, the core `--size-element-md` and `--spacing-4` defaults (32px and 1rem), and the registry Icon's default medium size from `IconDefaultSizeContext.ts` and `Icon.tsx` (1.25rem). The fills come from `neutralTheme.ts` and `neutralPalettes.generated.ts`: light accent/on-accent/surface are `#1b1b1b/#ffffff/#ffffff`, and dark are `#f1f1f1/#111111/#262626`. The SVG geometry and stroke defaults come from the lockfile-verified Lucide tarball described above.

`nav_icon_closure.browser.mjs` renders the reference in an isolated shadow root, then renders the actual showcase rows in the same capture frame using the port's own CSS. At a 16px root and device scale 1, it captures 144×96 PNGs in Neutral light and dark, rejects missing reference circle or glyph paint in any of the five slots, and compares every RGBA channel. The crop excludes the recipe titles, which the live browser suite checks separately. Run against the coordinator's showcase preview and CDP endpoint:

```sh
SHOWCASE_URL=http://127.0.0.1:8150 node tests/nav_icon.browser.mjs
SHOWCASE_URL=http://127.0.0.1:8150 node tests/nav_icon_closure.browser.mjs
```

### Blocked

**NavIcon:02 (PageNavHeader):** The public usage docs name `PageNavHeader`, but the complete pinned tree has no matching source and the port has no such host. Closing this part requires either approval to align `COMPONENT_CHECKLIST.md` with the two pinned hosts, or a separately sourced and approved PageNavHeader integration. Do not add a substitute under NavIcon. The checklist remains open.
