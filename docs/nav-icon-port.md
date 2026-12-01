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
- **Historical evidence:** All five `tests/nav_icon.rs` tests passed and the native showcase test target compiled during the earlier port. The tests cover forwarded attributes, semantic transparency, class/style composition, mount-listener placement, and decorative and meaningful TopNavHeading artwork. The saved overnight log `nav_icon.chrome.log` also reports a pass on integration head `017cc1c83c8a7b35777a8983ead76a3e08750136` with the current Neutral glyphs. This is not a pass for the updated suite or current integration head.
- **Coordinator rerun:** The browser suite checks both rows’ titles, glyph order and decorative status, 32px circles with centered 20px glyphs and 16px gaps, light/dark token paint, the mounted `SPAN`, and caller class/inline style precedence. It checks heading-owned padding and `aria-current`, computed names from text versus artwork, that all seven marks reject programmatic focus, and that Tab/Enter operate on the native links. It uses the two NavIcon-owned heading fixtures rather than counting unrelated examples in the TopNavHeading showcase. No browser run or Rust build was started for this handoff.
- **Manual checks still open:** Compare both named rows in Neutral light and dark with the pinned patterns at the same scale (circles, glyph paint/stroke, and gaps). A published-catalog comparison is separate from pin verification. With a screen reader, listen for “Workspace” from visible text with current-page state, and “Workspace home” from the artwork. The wrapper must not create a separate control or announcement.

```sh
SHOWCASE_URL=http://127.0.0.1:8150 node tests/nav_icon.browser.mjs
```

### Blocked

**NavIcon:02 (PageNavHeader):** The public usage docs name `PageNavHeader`, but the complete pinned tree has no matching source and the port has no such host. Closing this part requires either approval to align `COMPONENT_CHECKLIST.md` with the two pinned hosts, or a separately sourced and approved PageNavHeader integration. Do not add a substitute under NavIcon. The checklist remains open.
