# Inline Code

Authority: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, not the
published catalog. This port implements **Code**, not CodeBlock.

## Ownership and inventory

`packages/core/src/Code/Code.tsx` owns the single native `code` root. Its own
`Code/` directory, public target `astryx-code`, and `data-color` / optional
`data-size` reflection remain intact in `src/code/`. CodeBlock's compatibility
re-export does not transfer ownership to CodeBlock. No CodeBlock module is added.

| Source input | Dioxus input / behavior |
| --- | --- |
| required ReactNode children | required `Element` children, including rich/native children; escaped by Dioxus |
| color: primary (default), secondary, inherit | closed `CodeColor` enum |
| optional size: inherit | `Option<CodeSize>`; omission uses shared code scale, not surrounding size |
| ref | `onmounted: Option<EventHandler<MountedEvent>>`, on the root |
| className | `class`, appended to stable target |
| style / StyleX xstyle | native CSS `style` and consumer `class`, following the existing port convention; no StyleX runtime or StyleX object adapter |
| DOM / data / ARIA props | extended Dioxus `GlobalAttributes` / `attributes`, on the root |
| native events | direct `onclick` convenience prop; all other Dioxus event builders in `attributes`, including keyboard, pointer, focus, clipboard and drag handlers; no component interception |
| dir | defaults to `ltr` when omitted or supplied as `None`; caller values such as `rtl` / `auto` replace it |

Example of a native event without a dedicated convenience prop:

```rust
use astryx_dioxus::{Code, CodeColor, CodeSize};
use dioxus::events::onkeydown;
use dioxus::prelude::*;

let _ = rsx! {
    Code {
        color: CodeColor::Inherit,
        size: CodeSize::Inherit,
        attributes: vec![onkeydown(move |_| {})],
        "const count = 0"
    }
};
```

Visual reflection and owned class/style cannot be forged through the attribute
spread. Consumer CSS overrides compose after base paint; inline style wins as
ordinary native CSS. Dioxus's native global-attribute vocabulary is broader than
React BaseProps (which omits title, contentEditable, several obscure globals,
RDFa, microdata and dangerous HTML inputs); this is the existing port's native
attribute adapter, not a claim of identical React typing. There is no new
polymorphic root, custom color name, action, accessible name or focus target.

Code owns no context, hook, timer, listener, observer, state, task, subscription,
network operation, syntax highlighting or keyboard binding. Callers own any
work performed in their callbacks. Native content, selection and semantics stay
native. CSS is logical; the source's `dir=ltr` behavior is retained without
inventing extra bidi isolation properties.

## Tokens and appearance

Code consumes existing shared tokens; it defines **no duplicated token values**:

- typography: `--font-family-code`, `--text-code-size`;
- color: `--color-text-primary`, `--color-text-secondary`,
  `--color-background-muted`;
- geometry: `--spacing-1`, `--spacing-0`, `--radius-inner`.

Line height always inherits. Size inherits only when requested; font family
always remains code-family. Font weight is not reset (it inherits naturally).
Wrapping preserves both upstream `overflow-wrap:break-word` and
`word-break:break-word`. It does not introduce `pre`, white-space preservation,
block display, padding around line boxes, borders or min/max width.

CSS variables are read at the root and respond to theme/media/container
conditions. Code owns no breakpoint or theme compiler. Tests exercise viewport-
conditional token overrides and root-rem growth rather than duplicating shared
responsive theme infrastructure. Platform monospace fallback is intentionally
retained; no network font is required. The showcase's existing Figtree font is
bundled, though default source typography uses platform fonts.

## Original templates and source gaps

`examples/code_patterns.rs` includes all four original templates and their **17**
Code instances:

1. CodeShowcase: package command and variant references (5).
2. CodeInlineInParagraph: hooks in prose (3).
3. CodeVariousContent: variable, terminal, CSS, file path and shortcut text (5).
4. CodeAcrossTextSizes: heading, body, supporting, label (4).

Template content, including the historical `CodeBlock/Code.tsx` path and omitted
spaces after hook names in InlineInParagraph, is intentionally not silently
corrected. AcrossTextSizes' metadata says Code automatically matches the parent,
but its source omits `size`, while Code source/spec explicitly retain code-scale
size. The example starts with the omitted-size behavior and adds a labeled
checkbox to apply `CodeSize::Inherit` to all four samples, demonstrating how to
match the parent's font size and line height. The previous explicit inheritance
cases at 12/14/18/24px remain. The original templates import Code through the
CodeBlock compatibility entry; this example imports Code directly. Use Button
for actions such as copying, Link for navigation, and CodeBlock for standalone
or multi-line content.

The examples use the shared Heading, Text, Stack, and VStack components for the
pinned typography and spacing. None of those implementations or tokens are
copied into Code.

The upstream spec records testing gaps around wrapper roots, default typography,
paint, owned reflection precedence and RTL browser behavior. The new SSR/browser
checks explicitly cover these; upstream coverage is not presumed sufficient.

## Closure follow-up: Code-closure-01

Inspected the current implementation without changing production code. The saved
Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` changes only the Stack Toast
verification runner and its test; it contains no Code patch to recover.
`docs/queue-recovery.md` lists no Code recovery candidate. All 17 source blobs
in the existing manifest were independently checked against the local upstream
source tree, including Code.tsx, its spec, and CodeAcrossTextSizes metadata and
implementation; all matched the recorded pinned blob IDs. The projection SHA256
also matched.

The existing executable suites are `code` (Rust), `code.browser` (CDP, isolated
`code_patterns` example), and `code.contrast` (Node contrast model). Added
`color_and_size_axes_are_independent_and_never_add_actions` exercises all six
color/size combinations, rich children, a single native root, and absence of
controls, links, focus targets or authored accessible names. Extended browser
assertions check each named primary/secondary ink against its token, the four
Text Sizes context roots/content, and inherited line height even with omitted
size. Existing browser assertions compare default/inherited/restored font sizes
in all four contexts. Metadata's automatic-parent-sizing description conflicts
with the omitted-size template and component implementation; the existing
explicit inheritance toggle exposes this distinction without altering defaults.

Local follow-up checks: direct rustfmt on `tests/code.rs`, Node syntax check,
8/8 contrast-model cases, and manifest hash verification passed. Cargo, Chrome,
preview servers and the CDP suite were not run, per assignment. Runtime suites
are deferred to the coordinator; no device or spoken-output checks are claimed.

**BLOCKED — pinned appearance:** the checked-in HTML is a manual source
projection, not a reproducible capture of the upstream React/StyleX renderer.
Its computed geometry/paint comparison does not prove visual parity. Closure
requires upstream renderer captures at the pinned commit with reproducible
viewport, theme, font and state metadata, plus an executable image comparison
against the corresponding Rust output. No such capture/comparison is present;
the coordinator must supply or authorize that reference workflow. The existing
DOM/geometry assertions are not represented as image comparisons.

## Closure follow-up: Code-closure-05

Code:05–07 already exist in `examples/code_patterns.rs`; no production change
was needed. Reviewed the recovery notes and saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(the unrelated Stack Toast runner fix). Read the three pinned template/doc pairs
and independently verified all 17 source files against the manifest's Git blob
hashes using the local upstream archive.

Extended executable suite `code.browser` with explicit full-prose and ordered
code-text assertions for Inline, Showcase and Content Types. Each example must
retain primary ink and omitted size, with no controls, keycaps, preformatted
blocks, authored roles or tab stops. This protects the distinction between
content strings such as `secondary` or `Ctrl+Shift+P` and visual props/actions.
Added Rust test `technical_content_is_plain_children_not_a_style_or_action` in
suite `code`, covering the 13 assigned technical strings with native root,
unchanged text and identical defaults.

Passed locally: direct rustfmt, Node syntax check, Git whitespace check and the
17 pinned blob hash comparisons. Cargo and browser execution are intentionally
unrun; the coordinator must run the declared suites. No device or speech checks
are claimed. **BLOCKED for pinned appearance:** reproducible upstream
React/StyleX captures at the pin (with viewport/theme/font/state metadata) and an
executable image comparison against Rust output are still required. The existing
source-projection metrics are not raster evidence; parent closure stays open.

## Verification

- **Verification-only (Code:01–03, 05):** The existing component already
  implements the three color choices, the omitted/explicit `inherit` size
  contract, and semantic children and root ref without built-in actions. The
  Inline example already contained the pinned hook prose. No runtime behavior
  was replaced.
- **Showcase changes (Code:04, 06–07):** Restored the shared Heading/Stack/VStack
  composition from saved work. The browser suite now checks the three vertical
  frames and the size toggle in all four contexts: omitted, inherited, then
  omitted again.
- **Deferred to coordinator:** Build the example, run the Rust checks, and run
  the browser suite against the updated example. The assignment excludes running
  Rust builds or starting a browser/preview. The checklist remains open.

The native Rust regression covers FR6 with `Code { dir: direction, ... }` inside
RTL prose: `None` retains `dir="ltr"`, while explicit `rtl` and `auto` survive.
It also checks Dioxus renderer mutations when the override is cleared and set
again. These checks verify attribute forwarding, not visual bidi order or speech.

Run from the root (all cargo commands use `CARGO_INCREMENTAL=0`):

```sh
cargo test --locked --test code
cargo check --locked --example code_patterns --target wasm32-unknown-unknown
dx serve --example code_patterns --web --port 8087
python3 /tmp/astryx-interactive-cards-reference/browser_lock.py node tests/code.browser.mjs
node tests/code.contrast.mjs
```

Browser default URL is port8087; override `CODE_URL` if needed. It creates and
closes only its own CDP target. Neither the parent's preview nor browser is stopped.
The browser test uses checked-in `tests/fixtures/code-source-reference.html`, an
**independently transcribed source projection**, not a React/StyleX render or a
catalog capture. `code-source-manifest.json` records 17 Git-blob-SHA1-verified
source/spec/doc/template/dependency files and the projection SHA256. No live
reference or remote asset is needed. The dx development overlay attempts a Google
Inter import; the suite blocks HTTPS and verifies every remote request failed at
the network boundary. No remote font participates in the comparison. Comparison covers each original code
instance's text, computed paint/typography/geometry and line fragments at 320 and
1000 CSS pixels in both color schemes. Prose frames model the typography needed
for Code comparison, not a completed audit of Text/Heading or template containers.
This is deterministic property/geometry comparison, **not pixel-diff proof of
the pinned React renderer**.

Additional browser assertions cover native root/mounted data, native click and
raw keyboard callback forwarding, absence of component roles/tab stops/names,
caller text in Chromium's AX tree, explicit color/size inheritance, native RTL
overrides, unbroken wrapping, rem/conditional token updates and forced-color
`auto` behavior. The component adds no focus handling. The suite does not certify
forced-color background distinction, real AT speech or device input behavior.

Prior port verification (before the shared Heading/Stack update): fmt,
renderer-neutral no-default-features library check, full Rust tests, all-target
Clippy with `-D warnings`, WASM showcase and focused example checks, browser
suite, and contrast model passed. Those prior runs do not verify the new layout
and toggle assertions.

### Contrast and remaining boundaries

The source palettes are unchanged. The standalone contrast model passes 8/8
primary/secondary cases over source body/surface backdrops in light/dark, with
translucent muted background composited before calculation (minimum 5.425:1).
The background is decorative, not an interactive/essential graphic boundary.
Inherited/custom ink and arbitrary product backdrops are caller-dependent; this
is not a universal accessibility-conformance claim. No source colors were
silently repaired.

Unrun: pinned React/StyleX pixel capture, other browser engines/OS monospace
fallbacks, real-device touch/pen/selection, real screen-reader speech, exhaustive
user themes and shared responsive theme-compiler verification. Only Chromium
CDP's DOM/AX/computed layout was exercised in the earlier verification run.
The Code checklist remains open pending verification of the updated showcase.
