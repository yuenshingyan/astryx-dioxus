# AvatarGroupOverflow checkpoint

Compared with Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `AvatarGroup/AvatarGroupOverflow.tsx` (Git blob `9268d3582e43211e43ef1a39435f717aee1cce1d`), the component spec, and all three catalog templates and their source examples.

### Verification only

Saved work already implements all eight assigned items. No component, CSS, or showcase changes were needed.

| Items | Pinned source comparison |
| --- | --- |
| 01 | No separate size or shape prop; inherits [AvatarGroup](avatar-group-port.md) size, shape, and overlap. Short counts use the avatar's outer dimensions, and wider circular indicators grow into pills. |
| 02 | Required `count` drives the generated name, independent of the visible children. Negative counts clamp to zero. As upstream, callers should keep custom text consistent with the count. The Rust-only localized `label` override and any caller `aria-labelledby` must also describe that same count; the component cannot infer a number from arbitrary localized content. |
| 03 | Static indicators are named, non-action spans. `on_click` selects a native button with hover and focus-visible styles, and the existing interactive AvatarGroup example opens a member list. |
| 04–05 | The inline examples show three sliced avatars with the computed `+2`, and three avatars with `12+` and count 12. |
| 06–08 | The catalog examples show Team members (`12+`), Reviewers (`+2`), and the combined three-avatar `+5` and two-avatar `12+` rows. |

`tests/avatar_group_overflow.rs` now checks the static marker/tab-stop contract and a custom-text button's native type, inherited size/shape, and count-derived name. `tests/avatar_group_overflow.browser.mjs` now checks all six rows across the five examples, their overlap and height, and desktop Tab, Enter, Space, focus outline, hover paint, and accessibility-tree names. Source comparison and static checks do not establish rendered parity. At the previous checkpoint, Rust checks passed and Chrome covered count clamping, pill growth, custom names, and Enter activation; the expanded Rust and browser tests await the coordinator. Cross-browser shape/size, rendered comparison against upstream, touch behavior, and manual assistive technology remain open. The checklist stays open.

### Blocked

No implementation blocker for the assigned items. Browser runs, Rust build/test, and asset regeneration were intentionally left to the coordinator.

```sh
SHOWCASE_URL=http://127.0.0.1:8140 node tests/avatar_group_overflow.browser.mjs
```
