import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

const url=process.env.INDICATOR_FOCUS_RING_URL;
assert.ok(url,'INDICATOR_FOCUS_RING_URL is required for the compiled hook boundary probes.');
const properties=['outlineWidth','outlineStyle','outlineColor','outlineOffset'];
const painted=['var(--focus-outline-width)','var(--focus-outline-style)','var(--focus-outline-color)','var(--focus-outline-offset)'];
await withTarget(async({browser,send,evaluate,waitFor,exceptions})=>{
  console.log(`useIndicatorFocusRing lifecycle engine: ${browser.Browser}`);
  const press=async(key)=>{
    const code=key===' '?'Space':key;
    const vk={Tab:9,' ':32,ArrowRight:39}[key];
    for(const type of ['keyDown','keyUp'])await send('Input.dispatchKeyEvent',{type,key,code,windowsVirtualKeyCode:vk,...(key===' '&&type==='keyDown'?{text:' ',unmodifiedText:' '}:{})});
  };
  const frames=()=>evaluate('new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)))');
  const focus=id=>evaluate(`document.getElementById(${JSON.stringify(id)}).focus()`);
  // These fixture-control activations are programmatic click() calls, not native pointer input.
  const configure=id=>evaluate(`document.getElementById(${JSON.stringify(id)}).click()`);
  const outline=id=>evaluate(`(()=>{const el=document.getElementById('${id}-container').firstElementChild;return el?${JSON.stringify(properties)}.map(name=>el.style[name]):null})()`);
  const pointer=async(id)=>{
    const point=await evaluate(`(()=>{const el=document.getElementById('${id}');el.scrollIntoView({block:'center'});const r=el.getBoundingClientRect();return {x:r.x+r.width/2,y:r.y+r.height/2}})()`);
    await send('Input.dispatchMouseEvent',{type:'mouseMoved',...point});
    await send('Input.dispatchMouseEvent',{type:'mousePressed',button:'left',buttons:1,clickCount:1,...point});
    await send('Input.dispatchMouseEvent',{type:'mouseReleased',button:'left',buttons:0,clickCount:1,...point});
  };
  await send('Network.enable');await send('Network.setBlockedURLs',{urls:['https://*']});
  await send('Page.bringToFront');await send('Emulation.setFocusEmulationEnabled',{enabled:true});
  await send('Page.addScriptToEvaluateOnNewDocument',{source:`(()=>{window.ringEvents=[];for(const type of ['focusin','focusout','keydown','pointerdown'])document.addEventListener(type,event=>ringEvents.push({type,id:event.target.id,trusted:event.isTrusted,visible:event.target.matches?.(':focus-visible')}),true)})()`});
  await send('Page.navigate',{url});
  await waitFor(`document.querySelector('#ring-svg-input') && document.hasFocus()`);
  assert.deepEqual(await outline('ring-checkbox'),['','','','']);
  const boxes=()=>evaluate(`['owner','container'].map(part=>{const r=document.getElementById('ring-checkbox-'+part).getBoundingClientRect();return [r.x,r.y,r.width,r.height]}).concat((()=>{const r=document.querySelector('#ring-checkbox-container').firstElementChild.getBoundingClientRect();return [[r.x,r.y,r.width,r.height]]})())`);
  const before=await boxes();
  await focus('ring-before');await press('Tab');
  await waitFor(`document.activeElement.id==='ring-checkbox-input' && document.getElementById('ring-checkbox-owner').dataset.focusCount==='1'`);
  assert.equal(await evaluate(`document.activeElement.matches(':focus-visible')`),true);
  assert.deepEqual(await outline('ring-checkbox'),painted,'compiled Rust handler must paint all four shared-token longhands');
  assert.deepEqual(await boxes(),before,'outline changes no owner, container or indicator geometry');
  assert.equal(await evaluate(`(()=>{const el=document.querySelector('#ring-checkbox-container').firstElementChild;const s=getComputedStyle(el),r=el.getBoundingClientRect();return r.width>0&&r.height>0&&s.display!=='none'&&s.visibility==='visible'&&s.opacity==='1'})()`),true,'the outlined indicator is visible and has nonzero dimensions');
  assert.equal(await evaluate(`getComputedStyle(document.getElementById('ring-checkbox-owner')).outlineStyle`),'none');
  assert.equal(await evaluate(`document.getElementById('ring-checkbox-container').style.outlineWidth`),'');
  assert.equal(await evaluate(`document.querySelector('#ring-checkbox-container').firstElementChild.classList.contains('ring-picture-generation-1')`),true,'a caller rerender replaced className after the imperative paint');
  await press(' ');await waitFor(`document.getElementById('ring-checkbox-input').checked && document.querySelector('#ring-checkbox-container').firstElementChild.dataset.checked==='checked'`);
  assert.deepEqual(await outline('ring-checkbox'),painted,'selection/class rerenders preserve the imperative longhands');
  await press('Tab');await waitFor(`document.activeElement.id==='ring-radio-a-input'`);
  assert.deepEqual(await outline('ring-checkbox'),['','','','']);
  assert.deepEqual(await outline('ring-radio-a'),painted);
  await press('ArrowRight');await waitFor(`document.activeElement.id==='ring-radio-b-input' && document.getElementById('ring-radio-b-input').checked`);
  assert.equal(await evaluate(`document.getElementById('ring-radio-a-input').checked`),false);
  assert.deepEqual(await outline('ring-radio-a'),['','','','']);
  assert.deepEqual(await outline('ring-radio-b'),painted);
  assert.equal(await evaluate(`getComputedStyle(document.querySelector('#ring-radio-b-container').firstElementChild).borderRadius`),'50%');
  await press('Tab');await waitFor(`document.activeElement.id==='ring-replacement-input'`);
  assert.deepEqual(await outline('ring-replacement'),painted,'a replacement accepting no ring prop is still outlined by its owner');
  assert.equal(await evaluate(`getComputedStyle(document.querySelector('#ring-replacement-container').firstElementChild).borderRadius`),'50%');
  const preserved=await evaluate(`(()=>{const s=document.querySelector('#ring-replacement-container').firstElementChild.style;return [s.width,s.height,s.borderRadius,s.border]})()`);
  await press(' ');await waitFor(`document.getElementById('ring-replacement-input').checked && document.querySelector('#ring-replacement-container').firstElementChild.textContent==='✓'`);
  assert.deepEqual(await outline('ring-replacement'),painted);
  // Native CSS token substitution, not a simulated theme-provider API.
  await evaluate(`document.getElementById('use-indicator-focus-ring-examples').style.cssText='--focus-outline-width:3px;--focus-outline-style:dashed;--focus-outline-color:rgb(180, 20, 50);--focus-outline-offset:5px'`);
  assert.deepEqual(await evaluate(`(()=>{const s=getComputedStyle(document.querySelector('#ring-replacement-container').firstElementChild);return ${JSON.stringify(properties)}.map(name=>s[name])})()`),['3px','dashed','rgb(180, 20, 50)','5px']);
  await focus('ring-after');
  assert.deepEqual(await outline('ring-replacement'),['','','','']);
  assert.deepEqual(await evaluate(`(()=>{const s=document.querySelector('#ring-replacement-container').firstElementChild.style;return [s.width,s.height,s.borderRadius,s.border]})()`),preserved,'blur clears only outline longhands');

  // A fresh native pointer entry must be quiet even though it focuses and activates the input.
  const wasChecked=await evaluate(`document.getElementById('ring-checkbox-input').checked`);
  await pointer('ring-checkbox-owner');await waitFor(`document.activeElement.id==='ring-checkbox-input' && document.getElementById('ring-checkbox-owner').dataset.focusCount==='2'`);
  await waitFor(`document.getElementById('ring-checkbox-input').checked===${!wasChecked} && (document.querySelector('#ring-checkbox-container').firstElementChild.dataset.checked==='checked')===${!wasChecked}`);
  assert.equal(await evaluate(`document.activeElement.matches(':focus-visible')`),false);
  assert.deepEqual(await outline('ring-checkbox'),['','','','']);
  assert.equal(await evaluate(`ringEvents.some(e=>e.type==='pointerdown'&&e.trusted)`),true);
  await focus('ring-before');await press('Tab');await waitFor(`document.activeElement.id==='ring-checkbox-input'`);
  assert.deepEqual(await outline('ring-checkbox'),painted,'keyboard re-entry restores the outline');

  // The diagnostic guard remains focusable: a positive focus-visible result and
  // a delivered Rust owner callback prevent a vacuous native-disabled assertion.
  await focus('ring-guard-input');await waitFor(`document.getElementById('ring-guard-owner').dataset.focusCount==='1'`);
  assert.equal(await evaluate(`document.activeElement.id==='ring-guard-input' && document.activeElement.matches(':focus-visible') && !document.activeElement.disabled`),true);
  assert.deepEqual(await outline('ring-guard'),['','','','']);
  await focus('ring-after');await configure('ring-toggle-guard');await frames();await focus('ring-guard-input');
  await waitFor(`document.getElementById('ring-guard-owner').dataset.focusCount==='2'`);
  assert.deepEqual(await outline('ring-guard'),painted,'updated false option uses the same mounted hook/ref');
  await focus('ring-after');await configure('ring-toggle-guard');await frames();await focus('ring-guard-input');
  await waitFor(`document.getElementById('ring-guard-owner').dataset.focusCount==='3'`);
  assert.deepEqual(await outline('ring-guard'),['','','',''],'updated true option skips painting');
  assert.equal(await evaluate(`document.getElementById('ring-disabled-input').disabled`),true);
  await focus('ring-disabled-input');assert.equal(await evaluate('document.activeElement.id'),'ring-guard-input');
  assert.deepEqual(await outline('ring-disabled'),['','','','']);
  for(const id of ['ring-missing','ring-empty','ring-svg']){
    await focus(id+'-input');await waitFor(`document.getElementById('${id}-owner').dataset.focusCount==='1'`);
    assert.equal(await evaluate('document.activeElement.id'),id+'-input');
    assert.equal(await evaluate(`document.activeElement.matches(':focus-visible')`),true,`${id}: a positive focus-visible prerequisite exercises the ref/child guard`);
  }
  assert.deepEqual(await outline('ring-missing'),['','','','']);
  assert.equal(await outline('ring-empty'),null);
  assert.deepEqual(await outline('ring-svg'),['','','','']);
  await focus('ring-after');

  const ax=(await send('Accessibility.getFullAXTree')).nodes;
  for(const [name,role] of [['Receive updates','checkbox'],['Email','radio'],['Message','radio'],['Custom indicator with no ring prop','checkbox']]){
    assert.equal(ax.filter(n=>!n.ignored&&n.name?.value===name&&n.role?.value===role).length,1,`${name}: one native named control, no decorative duplicate`);
  }
  assert.equal(await evaluate(`Array.from(document.querySelectorAll('[id$="-container"]')).every(el=>el.getAttribute('aria-hidden')==='true'&&!el.hasAttribute('tabindex')&&!el.firstElementChild?.hasAttribute('tabindex'))`),true);
  // DOM focus() also produces trusted events. Only the explicit CDP commands
  // above establish keyboard/pointer input; this check does not prove physical input.
  assert.equal(await evaluate(`ringEvents.filter(e=>['focusin','focusout','keydown'].includes(e.type)).every(e=>e.trusted)`),true,'focus events are browser-generated, including those from focus(), rather than dispatchEvent simulations');

  await focus('ring-replacement-input');assert.deepEqual(await outline('ring-replacement'),painted);
  await evaluate(`window.oldRingTarget=document.querySelector('#ring-replacement-container').firstElementChild`);
  // click() does not move focus: removal ends a still-painted hook's scope.
  await configure('ring-toggle-mount');await waitFor(`document.getElementById('ring-controls')===null`);
  assert.deepEqual(await evaluate(`${JSON.stringify(properties)}.map(name=>oldRingTarget.style[name])`),['','','',''],'drop clears owned styles on the retained detached node');
  assert.equal(await evaluate('oldRingTarget.isConnected'),false);
  await configure('ring-toggle-mount');await waitFor(`document.getElementById('ring-checkbox-input')`);
  assert.equal(await evaluate(`document.getElementById('ring-checkbox-owner').dataset.focusCount`),'0');
  assert.deepEqual(await outline('ring-checkbox'),['','','','']);
  await focus('ring-before');await press('Tab');await waitFor(`document.getElementById('ring-checkbox-owner').dataset.focusCount==='1'`);
  assert.deepEqual(await outline('ring-checkbox'),painted);
  assert.deepEqual(exceptions,[]);
  console.log('useIndicatorFocusRing compiled lifecycle: native Tab/Space/radio arrows/pointer, raw focus-visible gating, live options, own-element geometry, ignored-prop replacement, tokens, boundary no-ops, AX and teardown/remount passed');
});
