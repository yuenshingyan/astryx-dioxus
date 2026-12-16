import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

const url=process.env.SHOWCASE_URL;
assert.ok(url,'SHOWCASE_URL is required for the compiled indicator-focus example.');
await withTarget(async({browser,send,evaluate,waitFor,exceptions})=>{
  console.log(`useIndicatorFocusRing showcase engine: ${browser.Browser}`);
  await send('Network.enable');await send('Network.setBlockedURLs',{urls:['https://*']});
  await send('Page.bringToFront');await send('Emulation.setFocusEmulationEnabled',{enabled:true});
  await send('Page.navigate',{url});
  await waitFor(`document.querySelector('#ring-checkbox-input') && document.hasFocus()`);
  await evaluate(`document.getElementById('ring-before').focus()`);
  for(const type of ['keyDown','keyUp'])await send('Input.dispatchKeyEvent',{type,key:'Tab',code:'Tab',windowsVirtualKeyCode:9});
  await waitFor(`document.activeElement.id==='ring-checkbox-input' && document.querySelector('#ring-checkbox-container').firstElementChild.style.outlineStyle==='var(--focus-outline-style)'`);
  assert.equal(await evaluate(`document.getElementById('ring-checkbox-input').matches(':focus-visible')`),true);
  assert.equal(await evaluate(`getComputedStyle(document.querySelector('#ring-checkbox-container').firstElementChild).outlineStyle`),'solid');
  assert.equal(await evaluate(`Number(document.getElementById('ring-checkbox-owner').dataset.focusCount)`),1,'compiled Rust owner handler received focus');
  assert.equal(await evaluate(`document.querySelector('#ring-guard-input')`),null,'diagnostic fixtures are not the regular showcase');
  await evaluate(`document.getElementById('ring-after').focus()`);
  assert.equal(await evaluate(`document.querySelector('#ring-checkbox-container').firstElementChild.style.outlineWidth`),'');
  assert.deepEqual(exceptions,[]);
  console.log('useIndicatorFocusRing mounted showcase: caller-owned ref, native Tab, token outline and blur passed');
});
