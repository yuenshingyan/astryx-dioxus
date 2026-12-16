import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send,evaluate,waitFor,exceptions}) => {
  const id = suffix => `document.getElementById(${JSON.stringify('shared-context-'+suffix)})`;
  const frames = () => evaluate('new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)))');
  const dot = `${id('avatar')}.querySelector('.astryx-avatar-status-dot')`;
  const axName = async suffix => {
    const {root} = await send('DOM.getDocument');
    const {nodeId} = await send('DOM.querySelector',{nodeId:root.nodeId,selector:'#shared-context-'+suffix});
    const {nodes} = await send('Accessibility.getPartialAXTree',{nodeId,fetchRelatives:false});
    return nodes[0]?.name?.value;
  };
  await send('Network.enable');
  await send('Network.setBlockedURLs',{urls:['https://*']});
  await send('Page.navigate',{url:process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8080'});
  await send('Page.bringToFront');
  await waitFor(`${id('avatar')}?.getAttribute('aria-label')==='Profile, Online' && document.hasFocus()`);
  await evaluate('document.fonts.ready');
  for (const [suffix,expected] of [['start','start'],['end','end'],['local-start','start']]) {
    assert.equal(await evaluate(`${id(suffix)}.classList.contains('astryx-layout-panel--${expected}')`),true);
  }
  assert.deepEqual(await evaluate(`['start','end'].map(side=>${id('local-none')}.classList.contains('astryx-layout-panel--'+side))`),[false,false]);
  assert.equal(await evaluate(`${id('end')}.classList.contains('astryx-layout-panel--open-header')`),true,'surface slot flags still reset');
  for (const direction of ['ltr','rtl']) {
    await evaluate(`document.getElementById('layer-shared-context-examples').dir='${direction}'`);
    await frames();
    const borders = await evaluate(`['start','end'].map(side=>{const s=getComputedStyle(document.getElementById('shared-context-'+side));return [s.borderLeftWidth,s.borderRightWidth];})`);
    assert.deepEqual(borders,direction==='ltr'?[['0px','1px'],['1px','0px']]:[['1px','0px'],['0px','1px']],'retained semantic area determines logical divider edge');
  }
  assert.equal(await evaluate(`${dot}.style.getPropertyValue('--_avatar-dot-size')`),'10px','Avatar size remains scoped despite shared label ownership');
  assert.equal(await axName('avatar'),'Profile, Online');
  await evaluate(`${id('draft')}.focus();window.sharedDraft=${id('draft')};window.sharedAvatar=${id('avatar')};window.sharedDot=${dot};window.sharedEnd=${id('end')};`);
  await send('Input.insertText',{text:'Retained shared owner draft'});
  for (const [control,profile,inner,is_mounted] of [
    ['away','Profile, Away','Inner, Away',true],
    ['clear','Profile','Inner',true],
    ['away','Profile, Away','Inner, Away',true],
    ['remove','Profile','Inner',false],
    ['restore','Profile, Back','Inner, Back',true],
  ]) {
    // Parent-state updates are programmatic; actual text entry is CDP input.
    await evaluate(`${id(control)}.click()`);
    await waitFor(`${id('avatar')}.getAttribute('aria-label')===${JSON.stringify(profile)} && ${id('inner')}.getAttribute('aria-label')===${JSON.stringify(inner)} && !!${dot}===${is_mounted}`);
    await frames();
    assert.equal(await evaluate(`${id('outer')}.getAttribute('aria-label')`),'Outer','inner Avatar owns its reporters');
    assert.equal(await evaluate(`${id('explicit')}.getAttribute('aria-label')`),'Explicit, Pinned');
    assert.equal(await evaluate(`${id('caller')}.getAttribute('aria-label')`),'Caller override');
    assert.equal(await axName('avatar'),profile,'AX name is not a speech assertion');
    assert.equal(await axName('caller'),'Caller override');
    assert.deepEqual(await evaluate(`[${id('draft')}===sharedDraft,${id('avatar')}===sharedAvatar,${id('end')}===sharedEnd,document.activeElement===sharedDraft,sharedDraft.value]`),[true,true,true,true,'Retained shared owner draft']);
    if (is_mounted) assert.equal(await evaluate(`${dot}.style.getPropertyValue('--_avatar-dot-size')`),'10px');
    if (control==='away'||control==='clear') assert.equal(await evaluate(`${dot}===sharedDot`),true);
    if (control==='restore') assert.equal(await evaluate(`${dot}!==sharedDot`),true,'a remounted reporter is fresh while its Avatar owner stays mounted');
  }
  assert.equal(await axName('standalone'),'Standalone');
  assert.deepEqual(exceptions,[]);
  console.log('Shared layer owners: side placement/RTL divider edges, scoped slot/size defaults, status label/AX updates and cleanup, nearest Avatar ownership, overrides and retained input/owner DOM passed (not speech/full-area parity)');
});
