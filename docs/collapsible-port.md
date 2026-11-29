# Collapsible checkpoint

The standalone Collapsible supports controlled and uncontrolled disclosure. Its native button owns the expanded state and points to the retained content node. A disabled trigger is perceivable but skipped in the tab order and cannot toggle. Leading chevrons mirror in RTL, and reduced motion removes the rotation transition.

For the pinned spec’s AR4, a web close now reads the panel’s actual focus before applying `hidden`, rather than inferring it from bubbling events. After the close commits, focus returns to the trigger only if it was inside when the panel closed and hasn’t moved to another control. Opening does not move focus. Renderers without a browser DOM retain the existing event-based recovery.

Source at Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `Collapsible.tsx` (`d38788c9503c4282eb81d231ace3ed285f42e050`), spec (`584e98f1f2f22d9a498770102610dbac798593c6`), and `useCollapsible.ts` (`d39c2eb9779d2ed9602262568c63d081e5230cd4`). [CollapsibleGroup](collapsible-group-port.md) owns grouped selection. Shared touch press behavior is outside this follow-up.

SSR covers the trigger-to-panel relationship and retained hidden content. The existing Chrome suite covers keyboard toggle, retained input state, controlled focus return, disabled behavior, RTL, reduced motion, and accessibility-tree exposure. It now includes regression cases for owner-set close when a child stops `focusin` or `focusout` from bubbling, and for preserving outside focus on open. The new cases were not run in a browser for this follow-up. Published visual parity and spoken output remain unverified; the checklist remains open.

## Named examples restored from saved work

Compared the component, its group and state hook, the spec and English docs, and all seven template sources and `.doc.mjs` files at the pin. The [showcase](../examples/showcase/collapsible.rs) restores these arrangements from `5db681d`, without changing the component state machine or replacing the prior interaction fixtures:

| Item | Pattern |
| --- | --- |
| 05 | **Controlled:** parent-owned Profile/Security/Billing selection, with Previous/Next and a step indicator. Like upstream, the owner refuses requests to clear the current step. |
| 06 | **FAQ:** four billing rows with built-in dividers and default balanced density, and body-semibold question labels. |
| 08 | **Multiple Mode:** three Cards with independent disclosure; Features and Pricing start open. |
| 09 | **Collapsible:** three single-mode rows sharing one Card; Notifications starts open. |
| 10 | **Single Mode:** one disclosure trigger per Section, using the trigger's default heading typography; General starts open. |
| 11 | **With Dividers:** three flat deployment rows with caller-placed Dividers and supporting metadata below each answer. |

## Verification only

- **01:** Existing controlled requests, uncontrolled updates and notifications, and group precedence were checked against the source. The new SSR/browser assertions cover standalone defaults without a group, standalone change notifications, and group notification precedence with conflicting standalone props.
- **02:** The existing disabled trigger guard, dimming, `aria-disabled`, and `tabindex=-1` leave open content visible. The browser test now includes real Tab navigation past an open disabled row.
- **03 (explicit positions and standalone default):** Existing end and leading RTL indicators were checked against the source; the browser assertions check their open/closed rotation and RTL mirroring.
- **04 (without a handle):** The existing always-visible trigger controls retained children via `hidden`. The added browser case checks that a following row moves immediately with normal motion preferences.

## Blocked

- **03 (group inheritance):** Dioxus currently resolves both omission and explicit `End` to `CollapsibleChevronPosition::End` before rendering. Distinguishing them requires an approved public prop change (such as `Option<CollapsibleChevronPosition>`) so that a child can still explicitly override a group's `Start`. The group presentation context would then supply the default and continue resetting inside children.
- **04 (animated layout):** No shared `AnimatedLayout` handle or commit-time measurement protocol exists in the port. The upstream owners are the shared `hooks/useAnimatedLayout` and `motion/animatedLayout` modules, not Collapsible. The corresponding out-of-scope Rust work is `src/hooks/use_animated_layout.rs`, `src/hooks/mod.rs`, `src/motion/animated_layout.rs`, `src/motion/layout_change_snapshot.rs` (or a renderer-specific commit adapter), and `src/lib.rs`. A local height transition would not meet the shared layout contract.
- **07 (Custom Disclosure):** The existing `use_collapsible` hook is crate-private. A headless example using the actual hook requires a public API and a re-export in the out-of-scope `src/lib.rs`. No alternate state machine was added to the example.

Targeted rustfmt, JavaScript syntax, and whitespace checks only. No Rust build, SSR execution, browser run, visual review, or CSS bundle regeneration was performed in this queue.
