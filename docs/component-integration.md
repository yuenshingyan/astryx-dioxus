# Saved-wave integration

This ledger tracks publication, not migration completion. Do not close checklist
requirements or parents merely because a PR merges.

## Recovery source

- Immutable saved-wave tip: `ec5ee244` (full SHA in the JSON inventory).
- Remote recovery branch: `origin/fix/toolbar-patterns-entry-point`.
- Original baseline: `046f571c` (PR #247).
- Inventory: [component-integration.json](component-integration.json).
- Ten saved agent plans remain the source of assignment outcomes, holds, and
  failure details. Read them at the saved-wave tip, not from a partial PR.

The JSON inventory covers all 261 component/support entries, including failed
assignments and held reviews. Its counts are cumulative saved-plan counts, not
counts from the last queue run. Saved `applied` means local integration only.

## Current verified inventory

**223 / 261 integrated; 38 outside integration.** TopNavMenu was verified
merged in [#546](https://github.com/yuenshingyan/astryx-dioxus/pull/546), advancing
222 → 223 after all five bounded details passed. Both unchanged Basic/Showcase
rendering gates and native interactions pass, including the preserved Home
failure without a new allowance. Glyph fallback, native rotation/reduction and
live observer teardown/ownership checks pass. Both exact-head CI events passed
on attempt one; checked/proposed/actual trees and six changed paths plus 3,463
unchanged tracked blobs were revalidated.
[Required acceptance receipt](prerequisite-implementation/TopNavMenu-acceptance.json)
preserves the original blocked receipt and all full-parent/manual limits.

createAnimator was verified
merged in [#544](https://github.com/yuenshingyan/astryx-dioxus/pull/544), advancing
221 → 222 after all eight bounded detail contracts passed. The actual named
showcase, independent precision/lifecycle checks and eight complete unmasked
original-runtime comparisons retain zero pixel tolerance. Both exact-head CI
events passed on their first attempt; checked/proposed/actual trees and all 26
changed paths plus 3,442 unchanged tracked blobs were revalidated.
[Required acceptance receipt](prerequisite-implementation/createAnimator.json)
records the source fingerprint, bounded proofs and remaining parent/manual gates.

ChatMessageList was verified
merged in [#531](https://github.com/yuenshingyan/astryx-dioxus/pull/531), advancing
220 → 221 after all eight bounded detail contracts passed. Its 1,927 Rust/doc
tests, 20 compiled browsers and 16 exact light/dark source replays retain full
parent/actual React/device/speech/hydration limits. The user-authorized source
correction is separately hash/ancestor authenticated; historical assignments and
failed CI237ef915 remain preserved, not retried. [Publication proof](chat-message-list-integration.json)
records corrected-head first-attempt push/PR CI, matching checked/proposed/actual
trees, merge ancestry and source revalidation. This ledger has its own gates.

CommandPaletteItem was verified
merged in [#527](https://github.com/yuenshingyan/astryx-dioxus/pull/527), advancing
219 → 220 with all six exact bounded details proved. Omitted highlight/selection
now inherit context; explicit false overrides, actual callback/scroll/press behavior
and both named templates are verified. Its full-migration parent remains open.
[Item publication proof](command-palette-item-integration.json) records both
first-attempt exact-head CI events, checked/proposed/actual tree equality,
fetched-main ancestry and all24 contribution-path/source fingerprint revalidation.
This ledger requires its own exact-head CI/merge; no source parent/manual credit,
retry, suppression, budget or comparator change is implied.
The nine hooks retain50 details, Group four, Item six, ChatMessageList eight,
createAnimator eight and TopNavMenu five: **81 bounded details**, with
**2,208 open IDs** and all fourteen bounded-slice full-migration parents still open.
The preceding [Group proof](command-palette-group-integration.json) retains
#518 and the218 →219 checkpoint, verified prerequisites #512–517, and strict
historical-assignment/report/result/archive/hold preservation.
TopNavMenu #502/#503 remains a historical partial recovery with its original
failure retained and no credit at that checkpoint. The later #546 source fix
and its separate bounded acceptance above supply the new advancement.
Earlier proofs retain their exact history, including useMediaQuery's authorized
CI rerun. Historical counts below retain their original checkpoints.

## Published components

| Component | PR | Verified merge on fetched main |
| --- | --- | --- |
| TopNavMenu | [#546](https://github.com/yuenshingyan/astryx-dioxus/pull/546) | `1878d6c29664c9189e26fc77dd4a592bdf152e49` |
| createAnimator | [#544](https://github.com/yuenshingyan/astryx-dioxus/pull/544) | `81b48bbc34ec6f6abdd458f095e37ee114afcaac` |
| ChatMessageList | [#531](https://github.com/yuenshingyan/astryx-dioxus/pull/531) | `3700071fdc0aceb1712d65c394de24cd38f663bc` |
| CommandPaletteItem | [#527](https://github.com/yuenshingyan/astryx-dioxus/pull/527) | `7b41bb4797b2c302a7619c564d0c6728d7729937` |
| CommandPaletteGroup | [#518](https://github.com/yuenshingyan/astryx-dioxus/pull/518) | `10b3703693d20c18596a5a60d603a5318cde38bd` |
| useTableFilterState | [#248](https://github.com/yuenshingyan/astryx-dioxus/pull/248) | `8671e3e3fb133d4819eb21252a3b64ee8dbd0cc8` |
| Divider | [#249](https://github.com/yuenshingyan/astryx-dioxus/pull/249) | `5d094598105706ed54be2bd39955404d20353ffd` |
| Toolbar | [#250](https://github.com/yuenshingyan/astryx-dioxus/pull/250) | `4049bb81f2cd5ec8cb9668f1b4e9995b1e6a3070` |
| ChatSystemMessage | [#252](https://github.com/yuenshingyan/astryx-dioxus/pull/252) | `b0bc17557354c5787e5802017501c03133f952fb` |
| CommandPaletteFooter | [#253](https://github.com/yuenshingyan/astryx-dioxus/pull/253) | `6e715a9a6a6692b8d3e34a2577f3b08c289043e1` |
| Section | [#254](https://github.com/yuenshingyan/astryx-dioxus/pull/254) | `7e3434a02249a5d88156b1145feaec389334ff7c` |
| SideNavHeading | [#255](https://github.com/yuenshingyan/astryx-dioxus/pull/255) | `1af4fca2a26961b7f3816716fb4d23026e7f75e7` |
| Center | [#257](https://github.com/yuenshingyan/astryx-dioxus/pull/257) | `439bf13186c2c135b835ef5928d168d77741d766` |
| TabMenu | [#258](https://github.com/yuenshingyan/astryx-dioxus/pull/258) | `b9d7f5bbac95db3734e8813d333c54cbc18a8238` |
| Heading | [#259](https://github.com/yuenshingyan/astryx-dioxus/pull/259) | `d1c1b9526b21bac693f55fef47bbe2616a709789` |
| AvatarGroup | [#261](https://github.com/yuenshingyan/astryx-dioxus/pull/261) | `a8ae672ffe2c97bb1e24b380e74341ab0699cfa3` |
| NavIcon | [#262](https://github.com/yuenshingyan/astryx-dioxus/pull/262) | `e4bf97b35c502a96b0ed13d69ba96ec178917574` |
| Icon | [#263](https://github.com/yuenshingyan/astryx-dioxus/pull/263) | `dba5a3fffada4acf081b9f7ab495ef2289dc39e4` |
| MetadataListItem | [#265](https://github.com/yuenshingyan/astryx-dioxus/pull/265) | `097221a72e6b0feb6a30fb8ca207aab6996c6392` |
| VisuallyHidden | [#266](https://github.com/yuenshingyan/astryx-dioxus/pull/266) | `7e91f766958b61a43ff4490d2849d1e47579247d` |
| TableCell | [#267](https://github.com/yuenshingyan/astryx-dioxus/pull/267) | `63a883315549556b2aee058f05d90805e1ad46e1` |
| TableBody | [#269](https://github.com/yuenshingyan/astryx-dioxus/pull/269) | `587a3e82b00f212669a8befebcf759af13e51b73` |
| TableFooter | [#270](https://github.com/yuenshingyan/astryx-dioxus/pull/270) | `2584e0a7c4919d90e51caf2ddf6b394a492497e8` |
| TableHeader | [#271](https://github.com/yuenshingyan/astryx-dioxus/pull/271) | `58634637aaeb672571a2bda77d1682eb498e2b74` |
| AppShell | [#272](https://github.com/yuenshingyan/astryx-dioxus/pull/272) | `9829d3a47d24a00562a62d60300e1937a80266da` |
| Avatar | [#273](https://github.com/yuenshingyan/astryx-dioxus/pull/273) | `1c1f21a49f01af52ac96fa815fd6dd7bc07da478` |
| AvatarGroupOverflow | [#274](https://github.com/yuenshingyan/astryx-dioxus/pull/274) | `d5b30b165123891baf0f1f7c2400d6ee8336fae9` |
| Banner | [#275](https://github.com/yuenshingyan/astryx-dioxus/pull/275) | `593f17e88a82b9b515f5a6333995b18ed6f00577` |
| BaseTypeahead | [#276](https://github.com/yuenshingyan/astryx-dioxus/pull/276) | `f83a29052e5778b6f0b7e2be816cf13eb1433d11` |
| BreadcrumbItem | [#277](https://github.com/yuenshingyan/astryx-dioxus/pull/277) | `d71485ff36ee5267a64b2bbe1f7e560885f124f6` |
| Breadcrumbs | [#278](https://github.com/yuenshingyan/astryx-dioxus/pull/278) | `778e763359ba9b77d7f9c04d8b6c81a4cf41b9ec` |
| Calendar | [#279](https://github.com/yuenshingyan/astryx-dioxus/pull/279) | `0f665119f98074c8f2b59abe8fd546b038cab3c6` |
| Carousel | [#280](https://github.com/yuenshingyan/astryx-dioxus/pull/280) | `1138f0d3539e8eabd96b3b15d1eedfb52fded138` |
| ChatComposerDrawer | [#281](https://github.com/yuenshingyan/astryx-dioxus/pull/281) | `8d99c4b65050edb4c25efb905ec1e4a4cb747b95` |
| ChatDictationButton | [#282](https://github.com/yuenshingyan/astryx-dioxus/pull/282) | `a51875789f45fb6ad51a099db5028cde76886dd2` |
| ChatLayout | [#283](https://github.com/yuenshingyan/astryx-dioxus/pull/283) | `ec56ebab7c928192c7c1e6fcb9f800f4da805471` |
| ChatLayoutScrollButton | [#284](https://github.com/yuenshingyan/astryx-dioxus/pull/284) | `de75e02089b14d0b76e66f3ebe83f4b21b9521ff` |
| ChatMessage | [#285](https://github.com/yuenshingyan/astryx-dioxus/pull/285) | `6a69f8840e382a06fdd5dacc2a5a36e16bf3bd97` |
| ChatMessageBubble | [#286](https://github.com/yuenshingyan/astryx-dioxus/pull/286) | `398c5231760a118dad10da70f4b05db2c1b86608` |
| ChatMessageMetadata | [#287](https://github.com/yuenshingyan/astryx-dioxus/pull/287) | `190d6ccb8303c463b0e31434ee35f7879e44891c` |
| ChatSendButton | [#288](https://github.com/yuenshingyan/astryx-dioxus/pull/288) | `e1f66f6b3210637a240f263ce7a0bbed4e8d6123` |
| ChatTokenizedText | [#290](https://github.com/yuenshingyan/astryx-dioxus/pull/290) | `4b9636815f7eb774318911fbde9cde81dd673c4a` |
| ChatToolCalls | [#291](https://github.com/yuenshingyan/astryx-dioxus/pull/291) | `bb31d589f57efd79e1c60f705be492b9e87b1ea9` |
| CheckboxIndicator | [#292](https://github.com/yuenshingyan/astryx-dioxus/pull/292) | `c99b81a9b54b76037478431083c46da3a233d608` |
| CheckboxInput | [#293](https://github.com/yuenshingyan/astryx-dioxus/pull/293) | `458c267f27db9de480670db3a208c60f56b780da` |
| CheckboxList | [#294](https://github.com/yuenshingyan/astryx-dioxus/pull/294) | `0c682c4c14519f679f197b3b19e83d03b86604a8` |
| CheckboxListItem | [#295](https://github.com/yuenshingyan/astryx-dioxus/pull/295) | `845664e1e85f82bfefc87cfa7bfc6cb3be23acef` |
| Citation | [#296](https://github.com/yuenshingyan/astryx-dioxus/pull/296) | `47cc2cbcd3d47a4781b67250dad34b63ec5add47` |
| Code | [#297](https://github.com/yuenshingyan/astryx-dioxus/pull/297) | `d4a7ef20ca5de3d2183f5add20bb0a3c3f99500e` |
| CodeBlock | [#298](https://github.com/yuenshingyan/astryx-dioxus/pull/298) | `077636723b3df5a6335118782ce84ac03a0c0783` |
| Collapsible | [#299](https://github.com/yuenshingyan/astryx-dioxus/pull/299) | `c8ed9870d2458a772d497a0fa246046205210cb2` |
| CollapsibleGroup | [#300](https://github.com/yuenshingyan/astryx-dioxus/pull/300) | `6b2036f7f6a0cd30d1c27b4d5bb866051a98430a` |
| CommandPaletteEmpty | [#301](https://github.com/yuenshingyan/astryx-dioxus/pull/301) | `70ef3861b7194320f7eafd263f8d9e444510b97e` |
| CommandPaletteInput | [#302](https://github.com/yuenshingyan/astryx-dioxus/pull/302) | `9c12dedf8b126aa07547339f7bdf0c53e0d1c057` |
| CommandPaletteList | [#303](https://github.com/yuenshingyan/astryx-dioxus/pull/303) | `55fa1ea1198ee5decec646dfbe37ff15a34c35f2` |
| ComplexSelector | [#304](https://github.com/yuenshingyan/astryx-dioxus/pull/304) | `cc91cc92afb792c453bd7c80b86eaa48475eaa67` |
| ContextMenuItem | [#305](https://github.com/yuenshingyan/astryx-dioxus/pull/305) | `71e461ea96207ff8eea56d504433ac231d50cbd7` |
| DateRangeInput | [#306](https://github.com/yuenshingyan/astryx-dioxus/pull/306) | `57063f185bd9c2da9338794022f2e1e3d033a6f0` |
| DateTimeInput | [#307](https://github.com/yuenshingyan/astryx-dioxus/pull/307) | `e49724b185b37b2111f809800a34aedb20457b25` |
| DialogHeader | [#308](https://github.com/yuenshingyan/astryx-dioxus/pull/308) | `70a793fd77a12b62ff47bc93b5d0fbd95ac7f03a` |
| Drawer | [#309](https://github.com/yuenshingyan/astryx-dioxus/pull/309) | `575d795fbb7b178af7a40ee2e8d21ff8bbf6c882` |
| DrawerHeader | [#310](https://github.com/yuenshingyan/astryx-dioxus/pull/310) | `4c706c5c687186205804d92bc48637840625413a` |
| DropdownMenuCheckboxItem | [#311](https://github.com/yuenshingyan/astryx-dioxus/pull/311) | `322c97b75aec29753160fbc6bdfa4d0c256e95d5` |
| DropdownMenuDivider | [#312](https://github.com/yuenshingyan/astryx-dioxus/pull/312) | `4b851f9b2155da1007976a8131be7e3bd817d3d9` |
| DropdownMenuItem | [#313](https://github.com/yuenshingyan/astryx-dioxus/pull/313) | `fbd015f55635bd9aeb839fbc026262e8a6986ac9` |
| DropdownMenuRadioGroup | [#314](https://github.com/yuenshingyan/astryx-dioxus/pull/314) | `456b72c988e689cc75d68b503e764a2de75e78c9` |
| DropdownMenuRadioItem | [#315](https://github.com/yuenshingyan/astryx-dioxus/pull/315) | `ee9f9cc63dbfe4021d6b05c6ed986872f82d8c59` |
| EmptyState | [#316](https://github.com/yuenshingyan/astryx-dioxus/pull/316) | `36bbcda8318b77e5ba2d35dde7c43b1681b46525` |
| FieldLabel | [#317](https://github.com/yuenshingyan/astryx-dioxus/pull/317) | `37cbff3642d2d75844e0fa5dafd703dded5bd054` |
| FieldStatus | [#318](https://github.com/yuenshingyan/astryx-dioxus/pull/318) | `a71e3b435fdedd5443d856c5273f1c47e080b09d` |
| FormLayout | [#319](https://github.com/yuenshingyan/astryx-dioxus/pull/319) | `7d676a12c7d1b992e21fe69a0265fc98d5a9213f` |
| Grid | [#320](https://github.com/yuenshingyan/astryx-dioxus/pull/320) | `9ace11a469c12af88ec921a67ea10fea9083cdd3` |
| GridSpan | [#322](https://github.com/yuenshingyan/astryx-dioxus/pull/322) | `34dd413adfe2ffa91cc6d17a2f90cad7580b67a9` |
| HStack | [#323](https://github.com/yuenshingyan/astryx-dioxus/pull/323) | `cc3d9eee0ccbcd1bd89dff6f907bd7f0f3f4589c` |
| HoverCard | [#324](https://github.com/yuenshingyan/astryx-dioxus/pull/324) | `6933470dce04b5539789b608ed1cf5c731b8de03` |
| InfoTip | [#325](https://github.com/yuenshingyan/astryx-dioxus/pull/325) | `b4061970843fd098e0e7909b0c7c8474eeb330e6` |
| InputGroupText | [#326](https://github.com/yuenshingyan/astryx-dioxus/pull/326) | `cee4eb69a3059b10bb9b3d783365b1b7b548dc29` |
| InternationalizationProvider | [#328](https://github.com/yuenshingyan/astryx-dioxus/pull/328) | `8daa96f43c44b48768220dd322a2946a6e690633` |
| LayerProvider | [#329](https://github.com/yuenshingyan/astryx-dioxus/pull/329) | `a27d53636761bde99a2380a40083f83b6cc99d4b` |
| Layout | [#330](https://github.com/yuenshingyan/astryx-dioxus/pull/330) | `5b479cb9fbdbd7b26e9672f2cc32b0b7d06520c0` |
| LayoutContent | [#331](https://github.com/yuenshingyan/astryx-dioxus/pull/331) | `dd0491329fd474c0fcd4bf2e725d1504bd493b2e` |
| LayoutFooter | [#332](https://github.com/yuenshingyan/astryx-dioxus/pull/332) | `845b5c604ee172cfa1ac9c1293b406d4ae8f7a0d` |
| LayoutHeader | [#333](https://github.com/yuenshingyan/astryx-dioxus/pull/333) | `df9027332342583b8e0f153bcd1af18c8cace87a` |
| List | [#334](https://github.com/yuenshingyan/astryx-dioxus/pull/334) | `546b61164e5c45afef94b0aec1f8e8bd41e8fc43` |
| MediaTheme | [#335](https://github.com/yuenshingyan/astryx-dioxus/pull/335) | `62bc184b25b03e4ec77ff4ffce561972f5d6f9e8` |
| MetadataList | [#336](https://github.com/yuenshingyan/astryx-dioxus/pull/336) | `a6da59bf2db3c8c21c9336b137cfbdd7e17794a9` |
| MobileNavToggle | [#337](https://github.com/yuenshingyan/astryx-dioxus/pull/337) | `9b5d549d4464546f22bedadf027c4c373140406f` |
| MoreMenu | [#339](https://github.com/yuenshingyan/astryx-dioxus/pull/339) | `7f74ccf4d1a13fb6fd3d1e78e1cd720c314a0ecc` |
| MultiSelector | [#340](https://github.com/yuenshingyan/astryx-dioxus/pull/340) | `ea806ac363fae35e91cf02468bb52c4c60b8ef1d` |
| NumberInput | [#341](https://github.com/yuenshingyan/astryx-dioxus/pull/341) | `9abfd1c4267ab3993e3646162e5db94f3930fef9` |
| OverflowList | [#342](https://github.com/yuenshingyan/astryx-dioxus/pull/342) | `fd5828797eb0897a692e1b9509602c1aee86a027` |
| Overlay | [#343](https://github.com/yuenshingyan/astryx-dioxus/pull/343) | `53e5687ee0e3f609c7d600694c6cbbfbf08a4ca8` |
| Pagination | [#344](https://github.com/yuenshingyan/astryx-dioxus/pull/344) | `94c43e13e033b70f8da948a0aab9ef3113b4306c` |
| RadioIndicator | [#345](https://github.com/yuenshingyan/astryx-dioxus/pull/345) | `06a7b9e980820369f8304104be00102e7ebdecc8` |
| RadioList | [#346](https://github.com/yuenshingyan/astryx-dioxus/pull/346) | `0a8dad4454b86c5406de71c9eaee4d8a2ea747e4` |
| RadioListItem | [#347](https://github.com/yuenshingyan/astryx-dioxus/pull/347) | `1e36120826755391eb0887ae670e4c1320255d3c` |
| RichTextView | [#348](https://github.com/yuenshingyan/astryx-dioxus/pull/348) | `a59e194bc56fa6e3c80d826d9f9f670371fc0c83` |
| ScrollableArea | [#350](https://github.com/yuenshingyan/astryx-dioxus/pull/350) | `d6ec79a7f75b51ecc7c87d09c3bf6a6ffb199192` |
| SelectorOption | [#351](https://github.com/yuenshingyan/astryx-dioxus/pull/351) | `b182512f872a5388ea98ac45a5c539436633130c` |
| SideNav | [#352](https://github.com/yuenshingyan/astryx-dioxus/pull/352) | `7dc6ee6bf42ba9b4226bcaf129dd3c93ee64c95d` |
| SideNavCollapseButton | [#353](https://github.com/yuenshingyan/astryx-dioxus/pull/353) | `be41237df00f3828e05546b7ba71766d6fc49bf5` |
| SideNavSection | [#354](https://github.com/yuenshingyan/astryx-dioxus/pull/354) | `e12f13fe922d6ac8106d7a2969d95ce6b602d90f` |
| Stack | [#355](https://github.com/yuenshingyan/astryx-dioxus/pull/355) | `8d21eb7230366b648b599c47ed5dc8c87ba55354` |
| StackItem | [#356](https://github.com/yuenshingyan/astryx-dioxus/pull/356) | `8e36fd50c215b8b1aaf91e802f58f35cb09a1f51` |
| Step | [#357](https://github.com/yuenshingyan/astryx-dioxus/pull/357) | `665276aae1ffd58fb42b1d6c8ad5b23777a3fef3` |
| Stepper | [#358](https://github.com/yuenshingyan/astryx-dioxus/pull/358) | `a9e2253283a6c639d4c501dd5baccb4cc54b7e35` |
| SyntaxTheme | [#359](https://github.com/yuenshingyan/astryx-dioxus/pull/359) | `43c4008c205f5d6324e05c795764d53735667fcd` |
| Tab | [#361](https://github.com/yuenshingyan/astryx-dioxus/pull/361) | `d60a5f353091c8901f0681b1865738dbe93ac81e` |
| TableRow | [#362](https://github.com/yuenshingyan/astryx-dioxus/pull/362) | `9357019819593923702c79c035507ab4a3d673de` |
| TableSelectionToolbar | [#363](https://github.com/yuenshingyan/astryx-dioxus/pull/363) | `5e89d2aaa6fd2f064d9c55fffa2c680282f8297b` |
| Text | [#364](https://github.com/yuenshingyan/astryx-dioxus/pull/364) | `9cd6216746028c17f93466197f4a1cc0d0cfea92` |
| TextArea | [#365](https://github.com/yuenshingyan/astryx-dioxus/pull/365) | `1b6ce957af52a68d4cec94af7183d5225c405cc6` |
| TextInput | [#366](https://github.com/yuenshingyan/astryx-dioxus/pull/366) | `c155992c008c155da9b17893b5fd337c8ff0baea` |
| Thumbnail | [#367](https://github.com/yuenshingyan/astryx-dioxus/pull/367) | `201655e366f429e6b4d7a66677763516a06ed97f` |
| Timer | [#368](https://github.com/yuenshingyan/astryx-dioxus/pull/368) | `f54b8c251249236e4370854ce881f27c40545830` |
| Timestamp | [#369](https://github.com/yuenshingyan/astryx-dioxus/pull/369) | `bf6989ab88906598f4dd78a1f11748943c90bc05` |
| ToggleButton | [#370](https://github.com/yuenshingyan/astryx-dioxus/pull/370) | `6e37249086f820b87e0f49c92b0ef63253cf8e2b` |
| ToggleButtonGroup | [#372](https://github.com/yuenshingyan/astryx-dioxus/pull/372) | `3e482a021531cd7ccde256e97b00e50b5bc2de16` |
| Tokenizer | [#373](https://github.com/yuenshingyan/astryx-dioxus/pull/373) | `23e2f297202ee8c76c739d49f1cb103b4b7ce8a1` |
| TopNav | [#374](https://github.com/yuenshingyan/astryx-dioxus/pull/374) | `058bfc98acafddcab4555fa28722e557a0e830f1` |
| TopNavHeading | [#375](https://github.com/yuenshingyan/astryx-dioxus/pull/375) | `f391c1420aea5bce7615b3eb1ccfcfb34db25511` |
| TopNavMegaMenu | [#376](https://github.com/yuenshingyan/astryx-dioxus/pull/376) | `f2a0eb7f44147805b510f2c0fe6401d008bc65aa` |
| TopNavMegaMenuFeaturedCard | [#377](https://github.com/yuenshingyan/astryx-dioxus/pull/377) | `1a8fb558f81e689748b3a0e6934ede22c30c4204` |
| TreeList | [#378](https://github.com/yuenshingyan/astryx-dioxus/pull/378) | `2b2a154193850c40c6c66ef8772e845b60a026f9` |
| TypeaheadItem | [#379](https://github.com/yuenshingyan/astryx-dioxus/pull/379) | `aeaf7be3d99a165f9781f8c65e3318895b046e54` |
| VStack | [#380](https://github.com/yuenshingyan/astryx-dioxus/pull/380) | `40699527d62dead0ea260eadc099d1f9437e3ed1` |
| useAnnounce | [#381](https://github.com/yuenshingyan/astryx-dioxus/pull/381) | `4f6c3c2c058dc8463b13510d62ac22b72c683c6f` |
| useAppShellMobile | [#383](https://github.com/yuenshingyan/astryx-dioxus/pull/383) | `95d89d024367616562cc7e92a46b82615fe0c08e` |
| useCalendarConstraints | [#384](https://github.com/yuenshingyan/astryx-dioxus/pull/384) | `06d4d088fb008d1f5ccb8c1c40dc460113259034` |
| useCalendarNavigation | [#385](https://github.com/yuenshingyan/astryx-dioxus/pull/385) | `bf759965bd85e3178fc2a7fce719703f88a998ac` |
| useClipboard | [#386](https://github.com/yuenshingyan/astryx-dioxus/pull/386) | `647737293fe103564e9529b1dfbc4a52a18b136f` |
| useCollapsible | [#387](https://github.com/yuenshingyan/astryx-dioxus/pull/387) | `c0da29cc6881828b80363bc66cf3c6569cda60bf` |
| useCollator | [#388](https://github.com/yuenshingyan/astryx-dioxus/pull/388) | `c1c04c5517cdfc6360f78bae633f7af8bf8a2285` |
| useDirection | [#389](https://github.com/yuenshingyan/astryx-dioxus/pull/389) | `d4ea0507dd6389522776390a20893a11e3f668c2` |
| useEntryAnimation | [#390](https://github.com/yuenshingyan/astryx-dioxus/pull/390) | `0e4fcb8d7d9eac67c194be2379e8c2f9e2eae4d7` |
| useFocusTrap | [#391](https://github.com/yuenshingyan/astryx-dioxus/pull/391) | `71e6bb799670c9df3e6ef4bb864ae2cfa110cfd9` |
| useHoverCard | [#392](https://github.com/yuenshingyan/astryx-dioxus/pull/392) | `b647f88b3e763653101f14d5b01fcb23c800e66a` |
| useInputStatusIcon | [#394](https://github.com/yuenshingyan/astryx-dioxus/pull/394) | `ac7395418b4e8d074cddbed7f95186cbdaf409fa` |
| useInteractiveRole | [#395](https://github.com/yuenshingyan/astryx-dioxus/pull/395) | `f55aa08405f8f080bd2ff39b90cc9eaf52446860` |
| useLinkComponent | [#396](https://github.com/yuenshingyan/astryx-dioxus/pull/396) | `439e714c176b96d6b22cf1c48918fb30b205db36` |
| useLinkify | [#397](https://github.com/yuenshingyan/astryx-dioxus/pull/397) | `282ec5df20e26eeb905eac104831129815d4ddd0` |
| useListFocus | [#398](https://github.com/yuenshingyan/astryx-dioxus/pull/398) | `2bd946931b90f4b3b52a1e95602ad1d7753d4fbc` |
| useLongPress | [#399](https://github.com/yuenshingyan/astryx-dioxus/pull/399) | `d61582cccc3ca607715ab27e2a9ac4f0e4b63cb3` |
| useMenuPress | [#400](https://github.com/yuenshingyan/astryx-dioxus/pull/400) | `5f7395116dd5865e322e720451e8dc9d26d89972` |
| useMultiCombobox | [#401](https://github.com/yuenshingyan/astryx-dioxus/pull/401) | `8d3b4ec62b14a20974858cc942cec4b4d2a38af7` |
| useOutlineFromDOM | [#402](https://github.com/yuenshingyan/astryx-dioxus/pull/402) | `8d2f578a6f77dc5816809452cf08415786d24402` |
| useOverlay | [#403](https://github.com/yuenshingyan/astryx-dioxus/pull/403) | `0dfb80e2973d69983ff00846725ef8aa68e13abd` |
| usePressFeedback | [#405](https://github.com/yuenshingyan/astryx-dioxus/pull/405) | `6db5b88d01ada1ddebc908875fe6843c3efd34a8` |
| useScrollOverflow | [#406](https://github.com/yuenshingyan/astryx-dioxus/pull/406) | `7711904dbefa218302e437d812b54765ee438acd` |
| useScrollableArea | [#407](https://github.com/yuenshingyan/astryx-dioxus/pull/407) | `121f2611e7b1957c8537e17465db9bfd881140f2` |
| useSnapPaging | [#408](https://github.com/yuenshingyan/astryx-dioxus/pull/408) | `2f7379adfbb0c02e63c5c37c62df2fd5b20bdc64` |
| useTableColumnResize | [#409](https://github.com/yuenshingyan/astryx-dioxus/pull/409) | `b989d6a3a30c78e727addb27f6e7951074d3feab` |
| useTableColumnSettings | [#410](https://github.com/yuenshingyan/astryx-dioxus/pull/410) | `6eb625686069df10e75d72052d6f0cbe8d023ed3` |
| useTableColumnSettingsState | [#411](https://github.com/yuenshingyan/astryx-dioxus/pull/411) | `3662a2a4e133f634007085facc459461cd3c3a53` |
| useTableGroupedRows | [#412](https://github.com/yuenshingyan/astryx-dioxus/pull/412) | `bdd1dc6ed9742b078486c9ddbc65574c18c59db9` |
| useTableRowIndex | [#413](https://github.com/yuenshingyan/astryx-dioxus/pull/413) | `ed9b42ef00a096860f0be0f7fa6db20b41f2234c` |
| useTableSelection | [#414](https://github.com/yuenshingyan/astryx-dioxus/pull/414) | `3987aa3954f0f23335291a6454c1985077b114b9` |
| useTableSelectionState | [#416](https://github.com/yuenshingyan/astryx-dioxus/pull/416) | `4b4ed2206926955f33001036cd486d5586ce8e67` |
| useTableSortable | [#417](https://github.com/yuenshingyan/astryx-dioxus/pull/417) | `6e9d1fa1e2b96d7d9455d24e981a1effe062ad02` |
| useTableSortableState | [#418](https://github.com/yuenshingyan/astryx-dioxus/pull/418) | `d69ce135fee48b216d9ff0affd58cf12ed44f3c7` |
| useTreeFocus | [#419](https://github.com/yuenshingyan/astryx-dioxus/pull/419) | `9f968b80185b790373e8eefe347b8d9b18b7ac8c` |
| useTruncation | [#420](https://github.com/yuenshingyan/astryx-dioxus/pull/420) | `b2d6f082e6682c810cb6744861dd9f10812f62c8` |
| useTableTreeState | [#422](https://github.com/yuenshingyan/astryx-dioxus/pull/422) | `dd7d10a0d6a2f20323802bfad2b2c2e12fb55ab9` |
| ChatComposer | [#423](https://github.com/yuenshingyan/astryx-dioxus/pull/423) | `c11da77fe5f6da3894d507808d84c7ce8ce72481` |
| CommandPalette | [#424](https://github.com/yuenshingyan/astryx-dioxus/pull/424) | `acd94b0b16c61172414fbd6ed1977da98a4e4554` |
| Dialog | [#425](https://github.com/yuenshingyan/astryx-dioxus/pull/425) | `faf89b6a21f1abc77af39fbf69d847e6cbb1c124` |
| FileInput | [#427](https://github.com/yuenshingyan/astryx-dioxus/pull/427) | `d0fa343284a37555a314b43b545fafea9c47e639` |
| Markdown | [#428](https://github.com/yuenshingyan/astryx-dioxus/pull/428) | `23cda0b32c30805a5b2b8cf1798620bfce3ffc2d` |
| TimeInput | [#430](https://github.com/yuenshingyan/astryx-dioxus/pull/430) | `b292a0ba8edc3946e1a35ce0cc0bf8c31f15e6a0` |
| Token | [#431](https://github.com/yuenshingyan/astryx-dioxus/pull/431) | `ad523818094bfffa4dc1240ea3ec0c762fa44323` |
| TopNavItem | [#432](https://github.com/yuenshingyan/astryx-dioxus/pull/432) | `bd5e9fefb586515c377ee13ca765ede227309e5d` |
| useCalendarDays | [#433](https://github.com/yuenshingyan/astryx-dioxus/pull/433) | `cb325f084b18d14e8065cdec0c40697a75cd6782` |
| useClickableContainer | [#434](https://github.com/yuenshingyan/astryx-dioxus/pull/434) | `349ff46cb8208b9705599c2b582c4e865d454f5d` |
| useHotkeys | [#435](https://github.com/yuenshingyan/astryx-dioxus/pull/435) | `5a6608c6e0f0e25b8d7afe6766d693d25b7a0628` |
| useImperativeAlertDialog | [#436](https://github.com/yuenshingyan/astryx-dioxus/pull/436) | `4ddc3b2930f334af1117313133d518bb9e61b079` |
| useInputContainer | [#437](https://github.com/yuenshingyan/astryx-dioxus/pull/437) | `94de6e86c0650d0e5544d82e708e3c76ae1acd63` |
| useLightbox | [#438](https://github.com/yuenshingyan/astryx-dioxus/pull/438) | `2fdb871e8b880205774d8ee1d409c7a4d0c8fb4a` |
| useTableTreeData | [#439](https://github.com/yuenshingyan/astryx-dioxus/pull/439) | `2b2c904055e3a0bfe94d849abd78496009298935` |
| useTypeahead | [#440](https://github.com/yuenshingyan/astryx-dioxus/pull/440) | `f43fbde07945ca1bc519050e72b6a8ac38a9c6d6` |
| useTheme | [#442](https://github.com/yuenshingyan/astryx-dioxus/pull/442) | `2247e17b1e7c4e3ebc12f828f9719cbba6ae183d` |
| Slider | [#443](https://github.com/yuenshingyan/astryx-dioxus/pull/443) | `6e244066ee7faab70711caa45faf70612270ffa7` |
| DropdownMenuSubMenu | [#444](https://github.com/yuenshingyan/astryx-dioxus/pull/444) | `055882daf78b0ef121596d55b3137aed10a894d3` |
| AvatarStatusDot | [#446](https://github.com/yuenshingyan/astryx-dioxus/pull/446) | `1cbe1f3b8d37c05df6dbe930567933e8399a8b01` |
| DropdownMenu | [#447](https://github.com/yuenshingyan/astryx-dioxus/pull/447) | `b6581ec92c98566116040ba8066dddf0cd60f821` |
| SegmentedControl | [#448](https://github.com/yuenshingyan/astryx-dioxus/pull/448) | `1e56ca67de1f410b934cabcabf2a1bfc456897a2` |
| SegmentedControlItem | [#449](https://github.com/yuenshingyan/astryx-dioxus/pull/449) | `f7eff807433b67963ae2623719cf644e230facd0` |
| TopNavMegaMenuItem | [#450](https://github.com/yuenshingyan/astryx-dioxus/pull/450) | `50ebcab99399b1eee704915dd426fac46bfd4197` |
| TableHeaderCell | [#451](https://github.com/yuenshingyan/astryx-dioxus/pull/451) | `e098d903863838d82aa8eadf9ae0f77453432afc` |
| ChatComposerInput | [#453](https://github.com/yuenshingyan/astryx-dioxus/pull/453) | `e47f71ee98acad3fe4cb61a66825fbddfd6b5c9c` |
| Typeahead | [#454](https://github.com/yuenshingyan/astryx-dioxus/pull/454) | `b139d814de6a39693db4cfe58a88b471d7914cb0` |
| useScrollLock | [#455](https://github.com/yuenshingyan/astryx-dioxus/pull/455) | `926ef0bd4ccc36fefc1b7d420aa1f6c71e0f81d7` |
| BottomSheet | [#456](https://github.com/yuenshingyan/astryx-dioxus/pull/456) | `e6881e976a0ccff1b2c4d17933a413c71e6667cc` |
| useThemeName | [#458](https://github.com/yuenshingyan/astryx-dioxus/pull/458) | `53546fd8a7a3b8a370c4feb499256c293e9fd7fa` |
| CheckIndicator | [#459](https://github.com/yuenshingyan/astryx-dioxus/pull/459) | `e0123faf0d7a778849bcb5c99d27f1582ed02741` |
| ContextMenu | [#460](https://github.com/yuenshingyan/astryx-dioxus/pull/460) | `bf278a8f393bc1c0f944df4595ef510101745329` |
| DropdownMenuGroup | [#461](https://github.com/yuenshingyan/astryx-dioxus/pull/461) | `68b5a5976dd688160ea7f1b839b85fb395fa724e` |
| MobileNav | [#462](https://github.com/yuenshingyan/astryx-dioxus/pull/462) | `32f1402a3f3ddef07e603793ecdffca329e740fa` |
| TabList | [#463](https://github.com/yuenshingyan/astryx-dioxus/pull/463) | `c8ca80b6ec1af2792b65d3295c9e4828be743301` |
| InputGroup | [#464](https://github.com/yuenshingyan/astryx-dioxus/pull/464) | `b31701d8e7b59ddbf62cb734f7a04646aff9b942` |
| Field | [#465](https://github.com/yuenshingyan/astryx-dioxus/pull/465) | `f79bf735611e1918021896f5e9bfcc01bb4e603e` |
| Selector | [#466](https://github.com/yuenshingyan/astryx-dioxus/pull/466) | `e1ab8daa8955c9279f0d8d049a831c7456a64214` |
| Theme | [#467](https://github.com/yuenshingyan/astryx-dioxus/pull/467) | `d74e60e5dada084ac51b7329e9bd0d2e0063c720` |
| Lightbox | [#468](https://github.com/yuenshingyan/astryx-dioxus/pull/468) | `bb8d83ec5a62d08d2c1ba31576b1809586642e98` |
| useStreamingText | [#469](https://github.com/yuenshingyan/astryx-dioxus/pull/469) | `436ad9f97779d9e68cc11f19c234d9556197787a` |
| Item | [#470](https://github.com/yuenshingyan/astryx-dioxus/pull/470) | `9ef0596b238e42477c65c8f373478a8b5619359f` |
| useTableFiltering | [#472](https://github.com/yuenshingyan/astryx-dioxus/pull/472) | `2e43b2d1217e5709e46427e7167fb1fb0ffe7316` |
| useDevWarning | [#474](https://github.com/yuenshingyan/astryx-dioxus/pull/474) | `78a387655c75d2788e83e8c63672fbfaccf3b8e4` |
| useLocale | [#475](https://github.com/yuenshingyan/astryx-dioxus/pull/475) | `b589de9d8770f1d1d97d28645da41422c60ef29e` |
| useMergedRefs | [#476](https://github.com/yuenshingyan/astryx-dioxus/pull/476) | `ffdf34e861d61648183a57e32fafaa7579243138` |
| useOverflow | [#477](https://github.com/yuenshingyan/astryx-dioxus/pull/477) | `684de2904e5d50b1c3dcb8ca593b2a5ba0f989b6` |
| AlertDialog | [#479](https://github.com/yuenshingyan/astryx-dioxus/pull/479) | `40d919fd9d1fae625ce8d88144ff0362a1906295` |
| Switch | [#480](https://github.com/yuenshingyan/astryx-dioxus/pull/480) | `1213e210afbdc999e35af929a55762e9025acd76` |
| PowerSearch | [#481](https://github.com/yuenshingyan/astryx-dioxus/pull/481) | `093a871642a495b320a70041b09897670ac4b23e` |
| usePowerSearchConfig | [#482](https://github.com/yuenshingyan/astryx-dioxus/pull/482) | `6c00c4ec915bbf82366f8cbb3ee423b1cc75058a` |
| useMediaQuery | [#492](https://github.com/yuenshingyan/astryx-dioxus/pull/492) | `e576c104f93c90524ed8b8b1009737b279231600` |
| useImageMode | [#494](https://github.com/yuenshingyan/astryx-dioxus/pull/494) | `c155ae4d823063f4f745b07c06525cf5badc589f` |
| useGridFocus | [#496](https://github.com/yuenshingyan/astryx-dioxus/pull/496) | `ede34a5352d5deff018851eff01f1e50ff233f6c` |
| useIndicatorFocusRing | [#498](https://github.com/yuenshingyan/astryx-dioxus/pull/498) | `c4d9f507339887adb3475866d86c2cd50276cbb8` |
| useTableStickyColumns | [#500](https://github.com/yuenshingyan/astryx-dioxus/pull/500) | `7c1b656cc9e078dbdd082d0bd8732e7ad487f48a` |
| useContainerReveal | [#504](https://github.com/yuenshingyan/astryx-dioxus/pull/504) | `fa55bde984473fa3de5e32f4a49def2640a4ac59` |
| useTablePagination | [#506](https://github.com/yuenshingyan/astryx-dioxus/pull/506) | `036c06f5e986e9014dac200df04dc0b84cf823bf` |
| useTableRowStatus | [#508](https://github.com/yuenshingyan/astryx-dioxus/pull/508) | `a6926ba92f751d46af01f7b26b8334ff65f06133` |
| useIcon | [#510](https://github.com/yuenshingyan/astryx-dioxus/pull/510) | `ec156d6d0644f3ebbc44fdabc89d9cdacb0c8e10` |

All listed components had passing focused checks and both full CI runs before merge. Toolbar
includes the shared-recipe entry-point fix. Existing completion blockers remain.

At checkpoint `6c00c4ec`, 209 entries have integrated preserved changes. Of the 261
inventory entries, 243 have at least one saved applied assignment: 205 are merged
and 38 still need publication or blocker review. The other 18 have no saved
applied assignment: four now have verified recoveries from preserved failed work,
and 14 remain outside integration. These are inventory counts, not a count of
required future PRs. No saved applied assignment does not mean no recoverable work. Historical failed assignments and held
requirements remain recorded even when related changes merge. Recovery does not
rewrite those outcomes or close migration requirements.

The completed preparation and verification queues retain their historical outcomes:
170 focused-verified, 11 runtime/review-blocked, and 74 held tasks. These include
IntegrationTooling and are not component-completion counts. The original
[publication plan](publication-plan.json) remains the record of that phase:
all 170 verified candidates are integrated. Its 11 blocked outcomes are historical,
not the current recovery status.

## Verification-blocker recovery

All 11 historical blockers now have separate successful recovery records in
[blocked-work-recovery.json](blocked-work-recovery.json). PRs #446–456 integrated
ten component contributions and IntegrationTooling. The tooling contribution is
[#452](https://github.com/yuenshingyan/astryx-dioxus/pull/452), not an extra component
inventory entry. Each exact head passed focused checks and push/PR CI. Proposed
and actual merge trees matched the checked tree. Fetched main contains every head.
Original blocked reports and failed receipts remain unchanged.

The code fixes preserve configured locale tags, later Typeahead dialog requests,
and requested parent sheets after noncancelable native dialog-group closure.
Browser-driver fixes retain native keyboard, drag and media-change behavior.
The 52-case TableHeaderCell matrix retains all 104 same-origin captures and exact
pixel assertions. Only its process resource budget changed from 75 to 120 seconds.
Other browser process budgets and product latency assertions did not change.
That recovery introduced 20 verifier and 3 classifier tests in CI.
Local checks were focused. Full Rust, no-default-feature, Clippy and WASM checks
ran in exact-head CI rather than being claimed as local checks.

[remaining-work-triage.json](remaining-work-triage.json) preserves the earlier
74-hold snapshot: 56 preparation blockers and 18 entries without prepared patches. Read-only
auditors proposed 13 extraction candidates, 33 missing-prerequisite cases,
12 saved-work investigations, 15 approval/scope reviews and one diagnosis.
Five of the 15 reviews concern coordinator-owned additive wiring, not automatic
requests for user approval. These are static proposals, not verified patches or
new approvals. Original holds and independent migration gates remain open.

Manual device, screen-reader speech, independent upstream rendering, API and
parent-review gates also remain open for merged components. Neither this recovery
nor its CI results establish migration completion. Revalidate changed code against
current main before every later integration.

## Reviewed saved extractions

All 13 proposed extraction candidates now have merged records in
[extraction-recovery-plan.json](extraction-recovery-plan.json) and individual
[extraction evidence](extraction-recovery-evidence/). PRs #458–470 passed focused
checks and both exact-head CI events. Their checked, proposed and actual trees
matched. Fetched main contains every publication head. Original preparation
reports, failed assignments and held reviews remain unchanged.

Item adds native actions, states and nested-control delegation without replacing
its existing field types or custom-root enum. Pinned source inspection found that
the saved candidate duplicated a Link-owned normalization helper. The integration
reuses the unchanged shared helper and corrects the new exact rel expectations to
its pinned case-sensitive result. CSS was regenerated without cascade changes.
Custom roots and Swipe remain open.

The streaming browser mapping now supplies the standalone Markdown example URL.
Live Dioxus/Markdown and reduced-motion checks ran instead of being skipped.
The verifier now has 21 Python tests, alongside the 3 classifier tests. Item also
passed existing Link/List/selector/menu/metadata browser regressions and four
earlier extraction suites on the final prefix. Local checks were focused; the
full Rust/no-default-feature/Clippy/WASM suite ran in exact-head CI.

CheckIndicator's optional independent pinned-reference raster comparison remains
blocked without `CHECKBOX_INDICATOR_REFERENCE_HTML`. Its actual semantic/token
and forced-color visibility checks ran. Source-derived raster checks elsewhere
do not establish independently executed upstream rendering or spoken output.

[followup-work-review.json](followup-work-review.json) records read-only review of
12 preserved-work candidates and five shared-wiring cases. No follow-up patch was
verified by that review. It rejects the saved TopNavMenu tolerance weakening and
retains original failures. Routine additive wiring has no automatic user-approval
gate. The locale review now has a compatibility-preserving public-export plan
that retains existing consumer fallbacks and tests. The user subsequently approved
the optional Table filtering prop and its exhaustive-props-literal compatibility
impact; that recovery is recorded below.

At that earlier follow-up checkpoint, there were 52 inventory entries outside
preserved-change integration: 38 with saved
applied assignments and 14 without them. Independent migration gates also remain
for merged entries. These counts do not establish migration completion.

## Approved Table filtering recovery

PR #472 integrates the saved filtering contribution under its Table plugin owner.
[table-filtering-recovery.json](table-filtering-recovery.json) records the user
approval, scoped source review, 27 passing Table Rust suites, strict focused
Clippy, 15 passing browser suites, no-default-feature library check, both passing
exact-head CI events, equal checked/proposed/actual trees, and main ancestry.
Three additional SSR regressions cover shared data, nested scope isolation, and
reactive variants/removal. The original saved assertions remain intact.

The implementation preserves separate upstream store and variant contexts,
current generated headers, tree/resize composition, TableColumn/TablePlugins
fields, and caller-owned filtering operations. No dependency, suppression,
comparator, budget or cascade-order change was made. This remains a partial
recovery: unsupported editors, the filter bridge, proportional column transforms,
header-derived names, live numeric drafts, independent appearance, device/speech
and parent gates remain open. Historical preparation and verification reports
remain unchanged. Full checks ran in CI; the full local suite was not rerun.

## Additive shared-hook recovery

PRs #474–477 recover the remaining four shared-wiring candidates. The
[shared-wiring recovery record](shared-wiring-recovery.json) and individual
[merge proofs](shared-wiring-evidence/) supplement the original blocked reports.
Both exact-head CI events passed for each; checked/proposed/actual trees and
fetched-main ancestry matched. No original assignment, dependency or suppression
was changed.

- `useDevWarning` passed exact native diagnostics, render-count and SSR checks in
  both debug and actual optimized release profiles. Its utility stays under
  `utils/dev_warning.rs`; browser console execution and other utility APIs remain
  separate gates.
- `useLocale` preserves all existing private consumer fallback behavior and
  tests. The new public hook reads exact provider tags or `en` without a provider;
  legacy consumers retain their `en-US` absent/empty fallback. Collator keeps its
  prior semantics through the public hook. Shared locale/browser regressions and
  all 77 library unit tests passed.
- `useMergedRefs` keeps ref storage/fan-out under the upstream utility owner and
  mount identity/lifetime under the hook owner. Native and mounted browser checks
  passed, including a new obsolete-callback rejection assertion. Cleanup uses
  Dioxus `None` notifications, not React returned cleanup functions.
- `useOverflow` preserves the existing OverflowList controller. Single-row fit
  math stays under the separate `hooks/computeOverflow` owner. Both the original
  DOM suite and a real Rust/WASM mounted fixture passed, including resize and
  owner unmount/remount; OverflowList regressions, doc tests and renderer-neutral
  checks also passed. Rows/caps, shared pre-paint scheduling and other documented
  source limits remain open.

[saved-work-after-wiring-review.json](saved-work-after-wiring-review.json) records
seven finite read-only follow-up reviews. These are proposals, not runtime
verification. Missing enclosing fixtures and hook implementations remain real
prerequisites; native input and original assertions must not be weakened to
publish a saved patch. Independent source/appearance/device/speech and parent
gates remain separate from integration. Full local checks were focused; the full
existing check suite passed in exact-head CI.

## Recovery from failed or interrupted saved work

PRs #479–482 recover four entries that had no saved applied assignment. Their
[recovery plan](saved-contribution-recovery.json) and
[individual proofs](saved-contribution-evidence/) retain original failure history,
focused checks, both exact-head CI events, equal checked/proposed/actual trees
and fetched-main ancestry. No queue result or parent hold was cleared.

- AlertDialog retains the original six-request pen/close-watcher phase and adds
  the saved sizing, exact AX, scrolling and input cases in a separate session.
  An outer coordinator deadline interrupted preview startup; only its identified
  preview/Chrome groups were stopped. The interrupted browser execution then
  passed with its unchanged suite budget and assertions.
- Switch combines both saved enclosing suites. Native event tracing proved that
  capturing descendant input blur at the window prematurely cleared held label
  press. The Switch-owned listener now handles window blur without capture, with
  an added cancellation regression. Exact opacity/contrast/touch assertions
  remain; the halo fixture now separately checks its real neighbor cap and the
  unchanged unconstrained 44px expectations. Shared hit-area math is unchanged.
- PowerSearch retains controlled callback/protection/status/autofocus/adaptive
  coverage and the separate actual-recipe/operator/filtering suite. Foreground,
  root and recipe/anchor readiness are explicit. Optional-chain assignment and a
  selector requiring an unnecessary Token aria-label were corrected without
  replacing current production or losing assertions.
- usePowerSearchConfig required the actual typed hook/generator/row projection,
  not just test wiring. The earlier static claim of implementation coverage was
  wrong; the review now carries an explicit coordinator correction. The pinned
  owner and legacy table APIs/operators remain intact. The Directory actually
  uses the hook, and keyboard coverage is supplemented by a trusted native
  pointer case. Six focused Rust targets (21 tests), five browsers, all 77 library
  units and renderer-neutral checks passed on the final prefix.

Current source/subset, independent appearance/device/actual-speech and parent
reviews remain open. The other three audited candidates still need enclosing
Dialog/Tooltip implementation, fixture and announcement work; their static
proposals are not runtime verification. Full local suites were not rerun; full
existing checks passed in exact-head CI. No dependencies, suppressions, retry,
comparator or suite-budget changes were introduced.

## Integration procedure

1. Start from fetched `origin/main` or an explicitly recorded stack parent in the
   integration worktree. Keep the recovery branch intact.
2. Review its saved assignments and final diff. Extract the existing component
   changes, not the queue merge commits or whole shared files by default.
3. Review `shared_path_candidates` and `unassigned_paths` before extraction.
   Candidate paths come from the longest matching declared scope. They are not
   verified file ownership or proof of a dependency. Broad scopes overlap.
4. Inspect imports, exports, CSS, showcase mounts, fixtures, and declared suites
   for dependencies. Merge prerequisites first. Never import unrelated changes
   just to make a component compile.
5. Run focused Rust/browser checks, CSS/format checks, and relevant example
   checks. Keep original assertions and record actual failures.
6. Commit and push a component-only PR. Require push and PR CI on its exact head.
   Check that the proposed merge tree equals the checked tree. Merge serially from
   a clean checkout with an unchanged PR head.
7. Check GitHub `MERGED`, actual tree equality, and fetched-main ancestry. Update
   the published list and JSON entry in the next integration commit.
8. Leave failed work in the recovery source or its preserved worker worktree.
   Do not reset failed tasks, rewrite evidence, or repeat implementation.

The JSON file records an inventory checkpoint. A later PR can have merged since
that checkpoint; consult its linked GitHub PR and fetched main before extracting
it again. No unattended publisher or background merge service is installed.
