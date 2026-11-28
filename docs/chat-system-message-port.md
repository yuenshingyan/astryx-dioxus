# ChatSystemMessage checkpoint

`src/chat/chat_system_message.rs` renders either a centered notice with an optional leading icon or a date marker composed with Divider. Neither variant creates a live region or focus target. Divider owns separator semantics and naming; the enclosing transcript owns announcements and scrolling.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`. The component (`d34edb3d0843d36dbf224295feb6aa327eb95c1f`), spec (`ac8854e9fb904ecd761dbbc55c00af29010328c2`), ChatMessageList source (`bdfb265682e7d7b5b33aa820b3c29aa5dcc93324`), and four catalog templates (metadata and TSX) were verified by Git blob hash against the pinned tree.

The showcase renders all 20 original rows inside five named ChatMessageList logs. Variants uses two lists with the original Default and Divider captions; Icon restores the supporting caption and uses the referenced Heroicons designs. All glyphs are bundled inline. The 480px preview width cap and accessible log names are local showcase choices.

Focused SSR checks exercise the actual showcase module: they verify the five polite, focusable logs and each log's row, separator, and glyph counts. Component-level SSR checks verify icon order and omission, root attributes, and delegated separator markup. The earlier static showcase had a Chrome check for named separators and narrow RTL wrapping without shrinking the icon. The new transcript layout still needs visual comparison (including narrow/RTL wrapping and painted divider lines); live announcement of an inserted notice needs browser and assistive-technology verification. The checklist remains open.
