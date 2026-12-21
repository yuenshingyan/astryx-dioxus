# TopNavMenu: direct original-runtime verification without installation

This supersedes the dependency-installation recommendation in
[top-nav-menu-source-investigation.md](top-nav-menu-source-investigation.md).
No JS/TS package, compiler, package manager or library dependency was installed.
The existing Chromium/CDP and Node built-ins were sufficient. No project package
manifest/lockfile, runtime, CSS, fixture, acceptance script or comparator changed.

## Original provenance

GitHub's public deployment API associates deployment7855413233 with exact source
commit `476a3153417dbf75c565f7df05b0784e94ddd59e`. Its successful status22424609486
identifies `https://astryx-4184giywf-fbopensource.vercel.app` as the deployed build.
Both raw API responses and the original served pages are retained.

The actual deployed component page was loaded and hydrated in existing Chrome,
not treated as verified merely because its loading skeleton had a page title.
Its examples use Neutral, as independently verified against the pinned
`ComponentPreviewTheme.tsx`. That is not the Core reference needed by this gate.

The deployed playground then executed the pinned, Git-blob-verified
`TopNavMenuBasic.tsx` body, retaining its original imports, Heroicons, item data and
component composition. Only its export moved into a caller-owned verification
wrapper. That wrapper supplies all13 exported Core default-token maps from the
original compiled `tokens.stylex` module:211 tokens, not candidate-derived values.
Missing maps are an error. This covers the recipe's Core styling, not full domain
or theme-system acceptance.

The playground's generated scope deliberately controls its outermost Theme and
does not export `tokenDefaults`. Its pinned generator was inspected rather than
silently accepting a Neutral render. A nested Theme uses the documented original
behavior that preserves the requested Core theme/mode. The verification checks
the actual scope and resolved neutral token against the original Core defaults.

## Executed observations

On Chrome159.0.8154.110, six original cases executed and were captured:
light/dark × closed/open/first-row-hovered. Source-native hover opened the actual
popover; DOM state, CSS hover and `aria-expanded` were checked. All88 recorded
pointer events were trusted. No synthetic DOM event replaced trusted input.
There were no observed Runtime exceptions in that successful probe.

Cross-process preview input must target the iframe CDP session with local
coordinates. Earlier parent-target input attempts did not reach the preview;
their failures remain preserved. Likewise an exploratory reparenting attempt is
not used as proof. The final source cases remain in their original React tree.

At disputed frame coordinate(113,8), all three original dark states paint
`[38,38,41,255]`. The retained canonical reference expects that value; the local
port's dark/open failure paints `[40,40,43,255]`. This independently supports the
reference at that point. It does not by itself establish the rendering root cause.

A separate full-frame original-versus-port diagnostic completed all six cases,
using the existing comparator with no corner-exception tiles:

| Case | Changed pixels (>1 RGB step) |
| --- | ---: |
| Light closed | 0 |
| Light open | 1020 |
| Light row hovered | 1020 |
| Dark closed | 23 |
| Dark open | 1062 |
| Dark row hovered | 1061 |

This stricter diagnostic does not replace the canonical gate. The source lives in
its deployed preview iframe, while the port uses its existing top-level capture
adapter; that context difference remains a limitation. All full frames and
metadata are retained, not filtered down to the disputed corner.

## Unchanged acceptance and evidence

The canonical gate remains failed on20 dark/open Home pixels. Trials matching
source background-color spelling and zero-width solid borders did not fix that
failure; both changes were removed. No tolerance, corner allowance, geometry,
capture matrix, timeout or canonical requirement was changed. No TopNavMenu
integration credit or merge is claimed. Public inventory remains221/261.

Evidence is retained under
`.git/astryx-evidence/top-nav-menu-source-e389bc76/hosted-original/`, including
`core-runtime-receipted/`, `original-vs-port/`, the failed attempts and archived
probe programs. `hosted-verification-manifest.json` hashes the preserved artifacts.
The temporary research programs are not left in the public `tests/` selector.

Checks: original runtime execution/theme/input guards; six source captures;
compiled Dioxus interaction checks; all-six-frame diagnostic; unchanged canonical
failure. No new Rust tests, Clippy, full CI, device, speech or hydration parity
acceptance ran in this verification phase. This is evidence, not completed migration.
