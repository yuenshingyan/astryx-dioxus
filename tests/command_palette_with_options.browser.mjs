import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';
assert.ok(process.env.COMMAND_PALETTE_SOURCE_URL, 'COMMAND_PALETTE_SOURCE_URL is required');
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.addScriptToEvaluateOnNewDocument', {source: `
    window.paletteListeners=new Map();
    window.paletteHoldClearTimers=false; window.paletteHeldClearTimers=new Map();let timerId=-1;
    const set=window.setTimeout.bind(window),clear=window.clearTimeout.bind(window);
    window.setTimeout=(fn,delay,...args)=>{
      if(delay===2000 && window.paletteHoldClearTimers){const id=timerId--;window.paletteHeldClearTimers.set(id,()=>fn(...args));return id;}
      return set(fn,delay,...args);
    };
    window.clearTimeout=id=>{if(!window.paletteHeldClearTimers.delete(id))clear(id);};
    const add=Element.prototype.addEventListener,remove=Element.prototype.removeEventListener;
    Element.prototype.addEventListener=function(type,fn,...rest){
      if(type==='mouseover'&&this.classList.contains('astryx-command-palette-list'))window.paletteListeners.set(this,(window.paletteListeners.get(this)||0)+1);
      return add.call(this,type,fn,...rest);
    };
    Element.prototype.removeEventListener=function(type,fn,...rest){
      if(type==='mouseover'&&this.classList.contains('astryx-command-palette-list'))window.paletteListeners.set(this,(window.paletteListeners.get(this)||0)-1);
      return remove.call(this,type,fn,...rest);
    };
  `});
  await send('Page.navigate', {url: process.env.COMMAND_PALETTE_SOURCE_URL});
  await send('Page.bringToFront');
  const input = `document.querySelector('input[role=combobox]')`;
  const list = `document.querySelector('.astryx-command-palette-list')`;
  const rows = `${list}?.querySelectorAll('[role=option]')`;
  const active = `document.getElementById(${input}?.getAttribute('aria-activedescendant'))?.dataset.value`;
  const busy = `Boolean(document.querySelector('.astryx-command-palette-input__spinner'))`;
  const values = async () => evaluate(`Array.from(${rows} ?? [], n => n.dataset.value)`);
  const click = id => evaluate(`document.getElementById(${JSON.stringify(id)}).click()`);
  const press = async (key, code) => {
    await send('Input.dispatchKeyEvent', {type:'keyDown', key, code:key, windowsVirtualKeyCode:code,
      ...(key === 'Enter' ? {text:'\r'} : {})});
    await send('Input.dispatchKeyEvent', {type:'keyUp', key, code:key, windowsVirtualKeyCode:code});
  };
  const reopen = async () => {
    await click('close'); await waitFor(`${input}.closest('[hidden]') && ${input}.getAttribute('aria-expanded')==='false'`);
    await click('open'); await waitFor(`${rows}?.length === 6`);
    await evaluate(`${input}.focus()`);
  };
  await waitFor(`${rows}?.length === 6`);
  await evaluate(`window.announcements=[]; window.announcementObserver=new MutationObserver(records => {
    const region=document.querySelector('[data-astryx-live-region="polite"]');
    if(region?.textContent && records.some(record=>{
      const target=record.target.nodeType===3 ? record.target.parentElement : record.target;
      return target===region || region.contains(target);
    }))window.announcements.push(region.textContent);
  }); window.announcementObserver.observe(document.body,{subtree:true,childList:true,characterData:true});`);
  await evaluate(`window.inputTrace=[];document.addEventListener('mouseover',event=>{
    const option=event.target.closest?.('[role=option]');if(option)window.inputTrace.push({type:'hover',value:option.dataset.value});
  },true);document.addEventListener('keydown',event=>window.inputTrace.push({type:'key',key:event.key}),true);`);
  assert.deepEqual(await values(), ['a','a2','b','d','blank','u']);
  assert.equal(await evaluate(active), 'b');
  assert.deepEqual(await evaluate(`Array.from(${rows}, n=>[n.dataset.value,n.getAttribute('aria-selected')]).filter(([,selected])=>selected==='true')`), [['b','true']]);
  // Match the actual owned groups to AX nodes, not sibling names.
  const {root}=await send('DOM.getDocument');
  const {nodeIds}=await send('DOM.querySelectorAll',{nodeId:root.nodeId,selector:'.astryx-command-palette-list > [role=group]'});
  const {nodes}=await send('Accessibility.getFullAXTree');
  for (const [index,name] of ['First','Second',''].entries()) {
    const {node:{backendNodeId}}=await send('DOM.describeNode',{nodeId:nodeIds[index]});
    const group=nodes.find(n=>n.backendDOMNodeId===backendNodeId);
    assert.equal(group?.role?.value,'group'); assert.equal(group?.name?.value,name);
  }
  await evaluate(`${input}.focus()`);
  await press('PageUp',33); await waitFor(`${active} === 'a'`);
  await press('ArrowDown',40); await waitFor(`${active} === 'a2'`);
  await press('ArrowDown',40); await waitFor(`${active} === 'b'`);
  await press('ArrowDown',40); await waitFor(`${active} === 'blank'`);
  assert.equal(await evaluate(`document.activeElement===${input}`),true);
  const pageY=await evaluate('scrollY');
  await evaluate(`${list}.style.height='80px'; ${list}.style.overflowY='auto'`);
  await press('PageDown',34); await waitFor(`${active} === 'u' && ${list}.scrollTop>0`);
  assert.equal(await evaluate('scrollY'),pageY,'keyboard scroll stays inside results viewport');
  const pointer=await evaluate(`(() => {
    const option=${list}.querySelector('[data-value="blank"]');
    const r=option.getBoundingClientRect(),bounds=${list}.getBoundingClientRect();
    ${list}.scrollTop+=r.y-bounds.y-8;
    const visible=option.getBoundingClientRect();
    return {x:visible.x+visible.width/2,y:visible.y+visible.height/2};
  })()`);
  const top=await evaluate(`${list}.scrollTop`);
  await send('Input.dispatchMouseEvent',{type:'mouseMoved',...pointer});
  await waitFor(`${active} === 'blank'`);
  assert.equal(await evaluate(`${list}.scrollTop`),top,'pointer highlight does not scroll');
  // Isolate subsequent keyboard tests from genuine hover events caused by scroll
  // moving rows under a stationary pointer (the trace is retained on failure).
  await send('Input.dispatchMouseEvent',{type:'mouseMoved',x:0,y:0});
  await click('callback'); await click('refuse');
  await evaluate(`${input}.focus()`); await press('PageUp',33); await press('Enter',13);
  await waitFor(`document.getElementById('activated').textContent === 'a:1'`);
  assert.equal(await evaluate(`document.getElementById('selected').textContent`),'b');
  assert.equal(await evaluate(`${input}.value`),'');
  assert.equal(await evaluate(`Boolean(${input}.getAttribute('aria-activedescendant'))`),false);
  await reopen(); await click('defer');
  await evaluate(`${input}.focus()`); await press('PageUp',33); await press('ArrowDown',40); await press('Enter',13);
  try { await waitFor(`document.getElementById('activated').textContent === 'a2:1'`); }
  catch(error) {console.error(await evaluate(`JSON.stringify({activated:document.getElementById('activated').textContent,selected:document.getElementById('selected').textContent,active:${active},focused:document.activeElement?.outerHTML,top:${list}.scrollTop,trace:window.inputTrace.slice(-25)})`));throw error;}
  assert.equal(await evaluate(`document.getElementById('selected').textContent`),'b');
  await click('commit'); assert.equal(await evaluate(`document.getElementById('selected').textContent`),'a2');
  await reopen(); await click('picker'); await reopen();
  assert.equal(await evaluate(`${input}.hasAttribute('aria-activedescendant')`),false);
  assert.deepEqual(await evaluate(`Array.from(${rows},n=>n.getAttribute('aria-selected'))`),Array(6).fill('false'));
  await evaluate(`${input}.focus()`);await send('Input.insertText',{text:'miss-one'});
  await waitFor(`window.announcements.filter(text=>text==='Nothing matches').length===1`);
  await evaluate(`${input}.select()`);await send('Input.insertText',{text:'miss-two'});
  await waitFor(`window.announcements.filter(text=>text==='Nothing matches').length===2`);
  // Hold only the shared channel's automatic expiry. A missing bootstrap clear
  // must not pass merely because its normal two-second timer eventually runs.
  await evaluate(`window.paletteHoldClearTimers=true;${input}.select()`);await send('Input.insertText',{text:'Alpha'});
  await waitFor(`window.announcements.some(text=>text==='Found 1 commands')`);
  assert.equal(await evaluate('window.paletteHeldClearTimers.size'),1);
  await evaluate(`${input}.select()`);await press('Backspace',8);
  await waitFor(`${rows}?.length===6 && document.querySelector('[data-astryx-live-region="polite"]').textContent===''`);
  assert.equal(await evaluate('window.paletteHeldClearTimers.size'),0,'bootstrap explicitly cancels automatic expiry');
  await evaluate('window.paletteHoldClearTimers=false');
  // Source callbacks below are controlled external boundaries, not a live network.
  await click('pending'); await waitFor(`${rows}?.length===6`);
  await evaluate(`${input}.focus()`); await send('Input.insertText',{text:'A'});
  try { await waitFor(`${busy} && window.paletteRequests?.size===1`); }
  catch (error) {
    console.error(await evaluate(`JSON.stringify({value:${input}?.value,busy:${busy},requests:window.paletteRequests ? Array.from(window.paletteRequests.values()).map(r=>r.query) : null,active:document.activeElement?.outerHTML,html:${list}?.outerHTML,cancelled:window.paletteCancelled})`));
    console.error(exceptions); throw error;
  }
  assert.deepEqual(await values(),['a','a2','b','d','blank'],'pending query narrows committed results');
  assert.equal(await evaluate(`${input}.hasAttribute('aria-activedescendant')`),false);
  await click('partial'); await waitFor(`${rows}?.length===1 && ${rows}[0].dataset.value==='partial'`);
  await evaluate(`${input}.focus(); ${input}.select()`); await send('Input.insertText',{text:'zz'});
  await waitFor(`${busy} && Array.from(window.paletteRequests.values()).some(r=>r.query==='zz')`);
  await click('late-publish');
  assert.equal(await evaluate(`${list}.textContent.includes('Obsolete')`),false);
  assert.equal(await evaluate(`${list}.textContent.includes('Nothing matches')`),false,'pending bootstrap-derived empty is not a settled-empty message');
  await evaluate(`Array.from(window.paletteRequests.values()).find(r=>r.query==='zz').finish([])`);
  await waitFor(`!${busy} && ${list}.textContent==='Nothing matches'`);
  await waitFor(`window.announcements.some(text=>text.includes('Nothing matches'))`);
  const closesBeforeEmptyEnter=await evaluate(`document.getElementById('close-requests').textContent`);
  await evaluate(`window.addEventListener('keydown',event=>queueMicrotask(()=>window.emptyEnterPrevented=event.defaultPrevented),{once:true});${input}.focus()`);
  await press('Enter',13);
  assert.equal(await evaluate('window.emptyEnterPrevented'),true,'empty Enter does not submit an enclosing form');
  assert.equal(await evaluate(`document.getElementById('close-requests').textContent`),closesBeforeEmptyEnter);
  await evaluate(`${input}.focus();${input}.select()`); await send('Input.insertText',{text:'z'});
  await waitFor(busy);
  assert.equal(await evaluate(`${list}.textContent`),'Nothing matches','settled empty content remains while next query is pending');
  await evaluate(`Array.from(window.paletteRequests.values()).find(r=>r.query==='z').finish([['x','Fetched one'],['y','Fetched two']])`);
  await waitFor(`!${busy} && ${rows}?.length===2`);
  await waitFor(`window.announcements.some(text=>text.includes('Found 2 commands'))`);
  await evaluate(`${input}.focus();${input}.select()`); await send('Input.insertText',{text:'old'});
  await waitFor(busy); await click('replace');
  await waitFor(`!${busy} && ${rows}?.length===1 && ${rows}[0].dataset.value==='new'`);
  assert.equal(await evaluate(`${input}.value`),'old','replacement source reruns the shown query');
  await click('late-publish'); assert.equal(await evaluate(`${rows}[0].dataset.value`),'new');
  // Closing the same mounted owner cancels its query and reopening bootstraps fresh.
  await click('pending');await evaluate(`${input}.focus();${input}.select()`);await send('Input.insertText',{text:'close-in-flight'});
  await waitFor(`${busy} && window.paletteRequests?.size===1`);
  await click('close');await waitFor(`${input}.closest('[hidden]') && window.paletteRequests.size===0`);
  await click('delayed');await click('open');
  await waitFor(`${busy} && Array.from(window.paletteRequests.values()).some(r=>r.query==='bootstrap')`);
  assert.equal(await evaluate(`${input}.value`),'','reopen discards the old pending query');
  await click('publish-all');assert.equal(await evaluate(`${list}.textContent.includes('Obsolete')`),false);
  await evaluate(`Array.from(window.paletteRequests.values()).find(r=>r.query==='bootstrap').finish([['boot','Fresh bootstrap']])`);
  await waitFor(`!${busy} && ${rows}?.length===1 && ${rows}[0].dataset.value==='boot'`);
  // Pending source is cancelled on actual owner removal, not just hidden by CSS.
  await evaluate(`${input}.focus();${input}.select()`);await send('Input.insertText',{text:'dispose'});
  await waitFor(`${busy} && window.paletteRequests?.size===1`);
  await evaluate(`window.removedList=${list}`);
  await click('owner-toggle');
  await waitFor(`!${input} && window.paletteRequests.size===0`);
  assert.equal(await evaluate(`window.removedList.isConnected`),false);
  await click('owner-toggle'); await waitFor(`${rows}?.length===6`);
  assert.equal(await evaluate(`${input}.value`),'');
  assert.equal(await evaluate(`document.getElementById('selected').textContent`),'b');
  assert.equal(await evaluate(`document.getElementById('activated').textContent`),'');
  await waitFor(`window.paletteListeners.get(window.removedList)===0 && window.paletteListeners.get(${list})===1`);
  await evaluate(`window.announcementObserver.disconnect()`);
  assert.deepEqual(exceptions,[]);
  console.log('Source palette: scoped grouping, native navigation/activation, controlled values, optimistic/partial/stale answers, announcements, source swap and owner disposal/remount passed');
});
