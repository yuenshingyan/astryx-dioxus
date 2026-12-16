import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

const url=process.env.GRID_FOCUS_URL;
assert.ok(url,'The isolated compiled grid_focus example URL is required.');
await withTarget(async ({browser,send,evaluate,waitFor,exceptions})=>{
  console.log(`useGridFocus lifecycle engine: ${browser.Browser}`);
  const vk={Tab:9,Enter:13,Home:36,End:35,PageUp:33,PageDown:34,ArrowLeft:37,ArrowUp:38,ArrowRight:39,ArrowDown:40};
  const press=async(key,modifiers=0)=>{
    for(const type of ['keyDown','keyUp'])await send('Input.dispatchKeyEvent',{type,key,code:key,windowsVirtualKeyCode:vk[key],modifiers,...(key==='Enter'&&type==='keyDown'?{text:'\r',unmodifiedText:'\r'}:{})});
  };
  const focus=id=>evaluate(`document.getElementById(${JSON.stringify(id)}).focus()`);
  const click=id=>evaluate(`document.getElementById(${JSON.stringify(id)}).click()`);
  const frames=()=>evaluate('new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)))');
  const input=async(id,text)=>{await evaluate(`document.getElementById('${id}').focus();document.getElementById('${id}').select()`);await send('Input.insertText',{text});await frames();};
  const active=()=>evaluate('document.activeElement.id');
  const tabs=()=>evaluate(`Array.from(document.querySelectorAll('#grid-probe-inner button'),el=>el.getAttribute('tabindex'))`);
  const move=async(key,target,modifiers=0)=>{await press(key,modifiers);await waitFor(`document.activeElement.id===${JSON.stringify(target)}`);};
  const count=()=>evaluate(`Number(document.getElementById('probe-log').dataset.count)`);
  await send('Network.enable');await send('Network.setBlockedURLs',{urls:['https://*']});
  // An inactive Chrome target can change activeElement without sending focusin.
  // These checks require a focused browser document, not only visible content.
  await send('Page.bringToFront');
  await send('Emulation.setFocusEmulationEnabled',{enabled:true});
  await send('Page.addScriptToEvaluateOnNewDocument',{source:`(()=>{
    window.gridProbeObservers=[];window.gridProbeKeys=[];
    document.addEventListener('keydown',event=>gridProbeKeys.push(event),true);
    const Native=MutationObserver;
    window.MutationObserver=class extends Native {
      constructor(callback){
        const entry={root:null,active:false,disconnects:0,deliveries:0};
        super((records,observer)=>{entry.deliveries++;callback(records,observer);});
        this.entry=entry;entry.fire=()=>callback([],this);
      }
      observe(root,options){
        if(root.id?.startsWith('grid-probe-')){this.entry.root=root;this.entry.active=true;if(!gridProbeObservers.includes(this.entry))gridProbeObservers.push(this.entry);}
        return super.observe(root,options);
      }
      disconnect(){this.entry.active=false;this.entry.disconnects++;return super.disconnect();}
    };
  })()`});
  await send('Page.navigate',{url});
  await waitFor('document.hasFocus()');
  await waitFor(`document.querySelector('#probe-cell-1[tabindex="0"]') && gridProbeObservers.filter(e=>e.active).length===2`);
  assert.deepEqual(await tabs(),['-1','0','-1','-1','-1','-1','-1']);
  assert.equal(await evaluate(`Array.from(document.querySelectorAll('[data-probe-cell]')).every(cell=>!cell.hasAttribute('tabindex'))`),true,'resolved buttons, not wrappers, own roving attributes');
  await focus('probe-cell-7');
  await waitFor(`document.getElementById('probe-cell-7').tabIndex===0 && document.getElementById('probe-cell-1').tabIndex===-1`);
  const point=await evaluate(`(()=>{const element=document.getElementById('probe-cell-2');element.scrollIntoView({block:'center'});const r=element.getBoundingClientRect();return {x:r.x+r.width/2,y:r.y+r.height/2};})()`);
  await send('Input.dispatchMouseEvent',{type:'mouseMoved',...point});
  await send('Input.dispatchMouseEvent',{type:'mousePressed',button:'left',buttons:1,clickCount:1,...point});
  await send('Input.dispatchMouseEvent',{type:'mouseReleased',button:'left',buttons:0,clickCount:1,...point});
  await waitFor(`document.activeElement.id==='probe-cell-2' && document.getElementById('probe-cell-2').tabIndex===0`);
  await move('Tab','probe-after');await move('Tab','probe-cell-2',8);
  await focus('probe-cell-1');await waitFor(`document.getElementById('probe-cell-1').tabIndex===0`);
  await focus('probe-before');await move('Tab','probe-cell-1');await move('Tab','probe-after');await move('Tab','probe-cell-1',8);
  const beforeNavigation=await evaluate(`Number(document.getElementById('probe-outcome').dataset.bubbled)`);
  await move('ArrowDown','probe-cell-7');await move('ArrowUp','probe-cell-1');
  await move('ArrowRight','probe-cell-2');await move('ArrowRight','probe-cell-3');
  await move('End','probe-cell-5');await move('Home','probe-cell-3');
  await move('End','probe-cell-7',2);await move('Home','probe-cell-6');
  await move('Home','probe-cell-1',2);
  const beforeUnknown=await evaluate(`Number(document.getElementById('probe-outcome').dataset.bubbled)`);
  assert.equal(beforeUnknown,beforeNavigation,'handled navigation stops Dioxus parent propagation');
  await move('Enter','probe-cell-1');
  assert.equal(await evaluate(`Number(document.getElementById('probe-outcome').dataset.bubbled)`),beforeUnknown+1);
  assert.equal(await evaluate('gridProbeKeys.at(-1).defaultPrevented'),false);
  await press('ArrowUp');await press('ArrowLeft');
  await focus('probe-cell-7');await press('ArrowRight');await press('ArrowDown');
  await waitFor(`Number(document.getElementById('probe-log').dataset.count)===4`);
  assert.equal(await evaluate(`document.getElementById('probe-log').textContent`),'before:1:3:g0|before:0:1:g0|after:2:1:g0|after:1:3:g0');
  await click('probe-generation');await focus('probe-cell-1');
  await press('PageUp',8);await press('PageDown',2);
  await waitFor(`Number(document.getElementById('probe-log').dataset.count)===6`);
  assert.equal(await evaluate(`document.getElementById('probe-log').textContent.split('|').slice(-2).join('|')`),
    'up:shift=true:ctrl=false:alt=false:meta=false:default=false:g1|down:shift=false:ctrl=true:alt=false:meta=false:default=false:g1');
  assert.equal(await evaluate('gridProbeKeys.at(-1).defaultPrevented'),true);
  assert.equal(await evaluate('gridProbeKeys.every(event=>event.isTrusted)'),true,'keyboard events came from native CDP input, not dispatchEvent');
  await click('probe-boundaries');const disabledCallbacks=await count();await press('ArrowUp');await frames();assert.equal(await count(),disabledCallbacks);
  await click('probe-boundaries');await press('ArrowUp');await waitFor(`Number(document.getElementById('probe-log').dataset.count)===${disabledCallbacks+1}`);
  assert.equal(await evaluate(`document.getElementById('probe-log').textContent.split('|').at(-1)`),'before:1:3:g1');
  await click('probe-block-event');const blocked=await count();await press('ArrowDown');await frames();
  assert.equal(await active(),'probe-cell-1');assert.equal(await count(),blocked);
  await click('probe-block-event');

  // This predicate changes without changing grid DOM; post-render configuration
  // must repair its old seed using the latest Rust callback options.
  await click('probe-second');await waitFor(`document.getElementById('probe-cell-2').tabIndex===0`);
  assert.equal(await evaluate(`document.getElementById('probe-cell-1').tabIndex`),-1);
  await focus('probe-cell-2');await press('ArrowLeft');await frames();assert.equal(await active(),'probe-cell-2');
  await click('probe-second');await focus('probe-cell-1');await click('probe-predicate');
  await move('ArrowLeft','probe-cell-0');
  await click('probe-predicate');await focus('probe-cell-1');
  await input('probe-columns','2');
  assert.equal(await active(),'probe-columns','editing options leaves keyboard focus on the caller input');
  await focus('probe-cell-1');await move('ArrowDown','probe-cell-3');
  await input('probe-columns','3');await focus('probe-cell-2');await click('probe-direction');await move('ArrowRight','probe-cell-1');await click('probe-direction');
  await input('probe-columns','0');await focus('probe-cell-1');await press('ArrowDown');await frames();assert.equal(await active(),'probe-cell-1');
  await input('probe-columns','3');
  await input('probe-selector','[');await focus('probe-before');await click('probe-focus-first');
  await waitFor(`document.getElementById('probe-outcome').dataset.value==='Some(false)'`);assert.equal(await active(),'probe-before');
  await input('probe-selector','[data-probe-cell]');

  for(const [index,target] of [[-2147483648,1],[2147483647,7],[4,5],[0,1]]){
    await input('probe-index',String(index));await click('probe-focus-cell');
    await waitFor(`document.activeElement.id==='probe-cell-${target}' && document.getElementById('probe-outcome').dataset.value==='Some(true)'`);
  }
  await click('probe-focus-first');await waitFor(`document.activeElement.id==='probe-cell-1'`);
  await click('probe-focus-last');await waitFor(`document.activeElement.id==='probe-cell-7'`);
  const helperBoundaries=await count();
  await click('probe-enabled');await focus('probe-before');
  for(const helper of ['probe-focus-cell','probe-focus-first','probe-focus-last']){
    await click(helper);await waitFor(`document.getElementById('probe-outcome').dataset.value==='Some(false)'`);assert.equal(await active(),'probe-before');
  }
  assert.equal(await count(),helperBoundaries,'imperative helpers never deliver boundary callbacks');
  await click('probe-enabled');await focus('probe-cell-7');
  await evaluate(`document.getElementById('probe-cell-2').setAttribute('tabindex','3')`);await frames();
  await click('probe-roving');await waitFor(`gridProbeObservers.filter(e=>e.active&&e.root.id==='grid-probe-inner').length===0`);
  const restored=['-1','0','3','-1','-1','-1','-1'];assert.deepEqual(await tabs(),restored,'ending ownership restores original and later caller-written values');
  await focus('probe-cell-7');await move('ArrowUp','probe-cell-1');assert.deepEqual(await tabs(),restored,'focus-only movement never changes caller tab indices');
  await click('probe-roving');await waitFor(`gridProbeObservers.filter(e=>e.active&&e.root.id==='grid-probe-inner').length===1`);

  await focus('direct-a');await move('ArrowRight','direct-empty');await move('ArrowRight','direct-aria');await move('ArrowLeft','direct-empty');
  assert.equal(await evaluate(`document.getElementById('direct-inner').hasAttribute('tabindex')`),false,'omitted resolver focuses cells, not descendants');
  await evaluate(`window.oldGridRoots=gridProbeObservers.filter(e=>e.active).map(e=>e.root);window.oldGridObservers=[...gridProbeObservers]`);
  await click('grid-probe-mount');await waitFor(`document.getElementById('grid-probe-inner')===null && gridProbeObservers.every(e=>!e.active)`);
  assert.deepEqual(await evaluate(`Array.from(oldGridRoots.find(e=>e.id==='grid-probe-inner').querySelectorAll('button'),e=>e.getAttribute('tabindex'))`),restored);
  // Explicit queued observer-delivery simulation after ownership ends. It must
  // not call dropped WASM closures; this is not a native observer delivery.
  await evaluate('oldGridObservers.forEach(entry=>entry.fire())');
  await click('grid-probe-mount');await waitFor(`document.getElementById('probe-cell-1')?.tabIndex===0 && gridProbeObservers.filter(e=>e.active).length===2`);
  await evaluate('oldGridObservers.forEach(entry=>entry.fire())');await frames();
  await focus('probe-cell-1');await move('ArrowDown','probe-cell-7');
  assert.equal(await count(),0,'old deliveries did not create callback records in the remounted owner');
  await click('grid-probe-mount');await waitFor('gridProbeObservers.every(entry=>!entry.active)');
  assert.deepEqual(exceptions,[]);
  console.log('useGridFocus compiled lifecycle: native keys, callbacks/modifiers, options, helpers, repairs, ownership restoration and teardown/remount passed');
});
