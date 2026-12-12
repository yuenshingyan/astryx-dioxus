# Pinned useAnnounce metadata

Unmodified upstream files downloaded from `meta/astryx` commit
`476a3153417dbf75c565f7df05b0784e94ddd59e`:

- `useAnnounce.doc.mjs`: `packages/core/src/hooks/useAnnounce.doc.mjs`
- `useAnnounceHookUsage.doc.mjs`: `packages/cli/assets/templates/blocks/components/Hooks/useAnnounceHookUsage.doc.mjs`

Reproduce each download with:

```sh
curl -fsSL https://raw.githubusercontent.com/meta/astryx/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/hooks/useAnnounce.doc.mjs
curl -fsSL https://raw.githubusercontent.com/meta/astryx/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/cli/assets/templates/blocks/components/Hooks/useAnnounceHookUsage.doc.mjs
```

`node tests/use_announce_closure.browser.mjs` imports these metadata objects and
asserts the lack of inline examples separately from the existing CLI block.
These are source references, not appearance captures. No visual parity claim is
made for the visually hidden imperative hook.
