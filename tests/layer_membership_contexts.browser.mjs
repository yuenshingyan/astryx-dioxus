import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send,evaluate,waitFor,exceptions}) => {
  const id = suffix => `document.getElementById(${JSON.stringify('membership-'+suffix)})`;
  const trigger = suffix => `${id(suffix+'-disclosure')}.querySelector('.astryx-collapsible-trigger')`;
  const radio = (owner,value) => `document.querySelector('input[name="membership-${owner}-radio"][value="${value}"]')`;
  const frames = () => evaluate('new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)))');
  const click = async node => {
    await evaluate(`${node}.scrollIntoView({block:'center'})`);
    await frames();
    const at = await evaluate(`new Promise((resolve,reject)=>{let previous='',stable=0,frames=0;const sample=()=>{const r=${node}.getBoundingClientRect();const next=[r.x,r.y,r.width,r.height,scrollX,scrollY].join(',');stable=next===previous?stable+1:0;previous=next;if(stable>=4)resolve({x:r.x+r.width/2,y:r.y+r.height/2});else if(++frames>240)reject(new Error('Disclosure target did not settle'));else requestAnimationFrame(sample);};requestAnimationFrame(sample);})`);
    for (const type of ['mouseMoved','mousePressed','mouseReleased']) {
      await send('Input.dispatchMouseEvent',{type,...at,button:type==='mouseMoved'?'none':'left',buttons:type==='mousePressed'?1:0,clickCount:1});
    }
  };
  const key = async (key,code,windowsVirtualKeyCode) => {
    await send('Input.dispatchKeyEvent',{type:'keyDown',key,code,windowsVirtualKeyCode});
    await send('Input.dispatchKeyEvent',{type:'keyUp',key,code,windowsVirtualKeyCode});
  };
  const assertCleared = async () => {
    for (const suffix of ['layer','deep']) assert.deepEqual(await evaluate(`[${id(suffix+'-disclosure')}.getAttribute('data-density'),${id(suffix+'-disclosure')}.getAttribute('data-divided')]`),[null,null]);
    assert.equal(await evaluate(`document.querySelector('input[value="detached"],input[value="deep-detached"]')===null`),true);
  };
  await send('Network.enable');
  await send('Network.setBlockedURLs',{urls:['https://*']});
  await send('Page.navigate',{url:process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8080'});
  await send('Page.bringToFront');
  await waitFor(`${id('missing-radio-owner')} && ${id('deep-missing-owner')} && document.hasFocus()`);
  await evaluate('document.fonts.ready');
  await assertCleared();
  assert.equal(await evaluate(`${id('outer-disclosure')}.dataset.density`),'compact');
  assert.equal(await evaluate(`${id('inner-disclosure')}.dataset.density`),'balanced');
  for (const [suffix,expected] of [['outer','false'],['layer','true'],['sibling','false']]) assert.equal(await evaluate(`${trigger(suffix)}.getAttribute('aria-expanded')`),expected);
  await click(trigger('layer'));
  await waitFor(`${id('group-events')}.textContent==='Outer changes: 1; inner changes: 0'`);
  for (const suffix of ['outer','layer','sibling']) assert.equal(await evaluate(`${trigger(suffix)}.getAttribute('aria-expanded')`),'false');
  await click(trigger('outer'));
  await waitFor(`${id('group-events')}.textContent==='Outer changes: 2; inner changes: 0'`);
  assert.equal(await evaluate(`${trigger('layer')}.getAttribute('aria-expanded')`),'false','single selection excludes the other value across the boundary');
  await click(trigger('deep'));
  await waitFor(`${id('group-events')}.textContent==='Outer changes: 2; inner changes: 1'`);
  for (const suffix of ['inner','deep']) assert.equal(await evaluate(`${trigger(suffix)}.getAttribute('aria-expanded')`),'false');
  await click(trigger('inner'));
  await waitFor(`${id('group-events')}.textContent==='Outer changes: 2; inner changes: 2'`);
  await evaluate(`${id('multiple')}.click()`);
  await waitFor(`${trigger('layer')}.getAttribute('aria-expanded')==='true'`);
  for (const suffix of ['outer','layer','sibling']) assert.equal(await evaluate(`${trigger(suffix)}.getAttribute('aria-expanded')`),'true');
  await click(trigger('layer'));
  await waitFor(`${id('group-events')}.textContent==='Outer changes: 3; inner changes: 2'`);
  assert.equal(await evaluate(`${trigger('outer')}.getAttribute('aria-expanded')`),'true','multiple selection preserves the other open value');
  assert.equal(await evaluate(`${id('standalone-events')}.textContent`),'Standalone changes: 0');
  await evaluate(`${id('draft')}.focus();window.membershipDraft=${id('draft')};window.membershipLayer=${id('disclosure-layer')};`);
  await send('Input.insertText',{text:'Retained membership draft'});
  // Programmatic settings updates isolate retention from native button focus transfer.
  await evaluate(`${id('density')}.click();${id('radio-enabled')}.click()`);
  await waitFor(`${id('outer-disclosure')}.dataset.density==='spacious' && !${radio('outer','outer-a')}.hasAttribute('aria-disabled')`);
  await frames();
  await assertCleared();
  assert.deepEqual(await evaluate(`[${id('draft')}===membershipDraft,${id('disclosure-layer')}===membershipLayer,document.activeElement===membershipDraft,membershipDraft.value]`),[true,true,true,'Retained membership draft']);
  for (const owner of ['inner','deep']) {
    const value = owner==='inner'?'inner-a':'deep-a';
    assert.deepEqual(await evaluate(`[${radio(owner,value)}.disabled,${radio(owner,value)}.getAttribute('aria-disabled'),${radio(owner,value)}.getAttribute('aria-describedby')]`),[false,null,null]);
  }
  await evaluate(`${radio('inner','inner-a')}.focus()`);
  await key('ArrowDown','ArrowDown',40);
  await waitFor(`${radio('inner','inner-b')}.checked && ${id('radio-events')}.textContent==='Outer changes: 0; inner changes: 1'`);
  assert.equal(await evaluate(`${radio('outer','outer-a')}.checked`),true);
  await evaluate(`${radio('outer','outer-a')}.focus()`);
  await key('ArrowDown','ArrowDown',40);
  await waitFor(`${radio('outer','outer-b')}.checked && ${id('radio-events')}.textContent==='Outer changes: 1; inner changes: 1'`);
  assert.equal(await evaluate(`${radio('inner','inner-b')}.checked`),true);
  await evaluate(`${id('radio-enabled')}.click()`);
  await waitFor(`${radio('outer','outer-b')}.getAttribute('aria-disabled')==='true'`);
  await evaluate(`${radio('inner','inner-b')}.focus()`);
  await key('ArrowUp','ArrowUp',38);
  await waitFor(`${radio('inner','inner-a')}.checked && ${id('radio-events')}.textContent==='Outer changes: 1; inner changes: 2'`);
  await assertCleared();
  await evaluate(`window.oldMembershipRadio=${radio('inner','inner-a')};${id('toggle-layers')}.click()`);
  await waitFor(`${id('disclosure-layer')}===null && ${id('radio-layer')}===null`);
  assert.deepEqual(await evaluate('[membershipDraft.isConnected,oldMembershipRadio.isConnected]'),[false,false]);
  await evaluate(`oldMembershipRadio.click();${id('multiple')}.click();${id('toggle-layers')}.click()`);
  await waitFor(`${id('missing-radio-owner')} && ${id('deep-missing-owner')} && ${trigger('layer')}.getAttribute('aria-expanded')==='true'`);
  await frames();
  assert.deepEqual(await evaluate(`[${id('draft')}!==membershipDraft,${id('draft')}.value,${radio('inner','inner-a')}.checked,${id('radio-events')}.textContent]`),
    [true,'',true,'Outer changes: 1; inner changes: 2']);
  await assertCleared();
  await click(trigger('layer'));
  await waitFor(`${id('group-events')}.textContent==='Outer changes: 4; inner changes: 2'`);
  await evaluate(`${radio('inner','inner-a')}.focus()`);
  await key('ArrowDown','ArrowDown',40);
  await waitFor(`${id('radio-events')}.textContent==='Outer changes: 1; inner changes: 3'`);
  assert.equal(await evaluate(`${id('standalone-events')}.textContent`),'Standalone changes: 0');
  assert.deepEqual(exceptions,[]);
  console.log('Layer scope membership: presentation reset with shared disclosure callbacks, local radio names/reasons/selection, missing-owner errors, nested isolation and retained settings-update draft passed (not AX rehosting/speech proof)');
});
