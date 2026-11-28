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

- All five `tests/nav_icon.rs` tests passed and the native showcase test target compiled via `cargo-slot test --locked --test nav_icon --example showcase`. The tests cover forwarded attributes, semantic transparency, class/style composition, mount-listener placement on the root, and decorative and meaningful TopNavHeading artwork. SSR/VDOM does not prove a live callback, computed name, or Tab sequence. Formatting, bundle, and browser-script syntax checks passed; the browser suite itself was not run.
- An earlier Chrome checkpoint for the fallback artwork verified token paint and centered geometry in light/dark, inert roots, TopNavHeading spacing, and the text-bearing link's AX name. It is not evidence for the current glyphs, custom styles, or live callback.
- After rebuilding the integrated showcase, run the existing suite below. It checks both named rows' order, glyph size and decorative status, 32px circles with centered 20px glyphs and 16px gaps, light/dark token paint, the actual mounted `SPAN`, caller class/inline style precedence, heading-owned padding and `aria-current`, computed link names from text versus artwork, and Tab/Enter on the native links rather than the marks.
- Compare both named rows in Neutral light and dark with the pinned patterns; capture the circles, glyph paint/stroke and gaps at the same scale. A published-catalog comparison is separate from pin verification. Manually listen to the two links with a screen reader: “Workspace” should be named by visible text (mark skipped), with current-page state on the link; “Workspace home” should be named by its artwork. The wrapper must not create a separate control or announcement. Live browser, raster and spoken-output evidence is outstanding.

```sh
SHOWCASE_URL=http://127.0.0.1:8150 node tests/nav_icon.browser.mjs
```

**Checklist gate:** The spec describes TopNavHeading and SideNavHeading, both exercised in the showcase. The public usage docs and checklist also name `PageNavHeader`, but there is no `PageNavHeader` source in the pinned tree and no such host in this port. Do not add a substitute under NavIcon. Closing that row requires either approval to align the checklist with the two pinned hosts, or a separately sourced and approved PageNavHeader integration. There is no missing shared registration API for these named artwork arrangements; the broader Icon/heading migrations are not closed by this work.
