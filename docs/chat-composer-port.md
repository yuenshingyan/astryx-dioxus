# Chat Composer: plain-text checkpoint

`src/chat/chat_composer.rs` composes the existing ChatComposerInput and ChatSendButton. The caller can own the draft or let the composer keep it locally. Enter and Send submit trimmed nonblank text and request clearing the draft. Stop remains available while editing is disabled. The composer also provides drawer, header, and footer action slots.

Pinned Meta Astryx sources at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `Chat/ChatComposer.tsx` (`ac67fbeb71b70ae4d1039705ad2d821dcce89dfb`), its spec (`d96536c26f36578b77a040ecf4d62d7fcc196bfd`), and the showcase (`0eb011e4792727bee6de8915c386b79df53a3df7`). The adapted showcase retains the width and placeholder and uses a simulated running state to exercise Stop. It does not send any messages over a network.

All five Rust checks and the Chat Composer, Chat Composer Input, Chat Send Button, and showcase-navigation Chrome suites passed. The focused suite verified blank-input gating, button and keyboard submission, draft clearing, and Stop while the editor was disabled. Custom input and send-button slots, status announcements, density options, rich entry, and visual parity remain open. The checklist remains open.

## ChatComposer-closure-01 audit

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`,
`docs/queue-recovery.md`, and the pinned upstream implementation and spec above.
The saved result is the baseline, not proof of closure. The recovery notes list no
verified ChatComposer recovery. No production behavior was changed in this audit.

Added `chat_composer_closure` SSR assertions for enabled editor/disabled empty Send
defaults, disabled nonempty draft, and enabled Stop without an optional callback
while the editor is disabled. Added controlled and fixed-owner showcase fixtures
and `chat_composer_closure.browser` assertions for edit callbacks, parent value
replacement, trimmed Send and Enter submissions, clear requests, and a parent that
declines clearing. The existing `chat_composer.browser` suite covers uncontrolled
editing, blank gating, trimming, clearing, and stopping disabled streaming work.
These are executable suites, not execution results from this assignment.

Remaining assigned gaps:

- **01:** No density prop exists. Pinned `compact` changes body padding/gap;
  `balanced` and `spacious` intentionally have identical source geometry (FR6).
  Do not invent a distinct spacious layout while upstream OQ3 is open.
- **02:** No elevation prop or keyboard-only editor focus-ring integration exists.
  A DOM/class assertion would not establish pinned visual parity. **BLOCKED:**
  reproducible pinned reference captures (theme, viewport, font, density,
  elevation, hover, keyboard-editor focus, pointer-editor focus, action focus)
  and permission to store their fixtures outside this assignment's allowed files
  are needed for an actual pixel-comparison test. No visual comparison was run
  or supplied here.
- **03:** Existing draft ownership and submission behavior is covered by the
  existing uncontrolled browser suite and the new controlled suite, pending
  coordinator execution.
- **04:** Default flags and send/stop controls are covered, but the default editor
  is still a textarea. Token capability depends on completing the upstream-owned
  ChatComposerInput rich editor, serialized-token insertion/serialization and
  context integration; standalone token rendering is not equivalent. See
  `chat-composer-input-port.md`. This part remains incomplete.

Local verification: Node syntax check for the new browser suite, evidence JSON
parsing, direct rustfmt on the two changed Rust files, and `git diff --check`. Cargo, Chrome, services, device checks, spoken output and
visual captures were not run. Coordinator execution is required for both new
suites and the existing `chat_composer` browser suite. Parent closure stays open.
