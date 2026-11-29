# AvatarGroupOverflow checkpoint

Compared with Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `AvatarGroup/AvatarGroupOverflow.tsx` (Git blob `9268d3582e43211e43ef1a39435f717aee1cce1d`), the component spec, and all three catalog templates and their source examples.

The existing component matches the source structure: it inherits size, shape, and overlap from [AvatarGroup](avatar-group-port.md), defaults to a named non-action span, and renders a native button with hover and focus-visible styles when `on_click` is provided. Short counts use the avatar's dimensions including its ring, and wider circular indicators grow into pills. Negative counts clamp to zero. As upstream, custom children replace only the visible `+N`; callers should keep custom text consistent with the real hidden count. The existing Rust-only `label` prop remains a localized name override and must describe that same count.

`examples/showcase/avatar_group_overflow.rs` includes both inline patterns (a computed count after slicing and `12+` with count 12), the three-avatar Reviewers (`+2`) and Team members (`12+`) templates, and the combined showcase with three avatars for `+5` and two for `12+`. The existing interactive AvatarGroup example shows the overflow opening a member list.

At the previous checkpoint, Rust checks passed and Chrome covered count clamping, pill growth, custom names, and native keyboard activation. Cargo and browser checks were not rerun for this update. Remaining verification: build and rendered comparison of the five updated arrangements against the pinned examples, cross-browser inherited shape/size and hover/focus behavior, touch behavior, and manual assistive-technology checks.

```sh
SHOWCASE_URL=http://127.0.0.1:8140 node tests/avatar_group_overflow.browser.mjs
```
