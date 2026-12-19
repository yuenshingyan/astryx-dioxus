import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';

assert.ok(process.env.LAYER_HOST_URL,'compiled HoverCard hosting example required');
const source=(await Promise.all(['../src/utils/shared_realm.js','../src/layer/popover_operations.js'].map(path=>readFile(new URL(path,import.meta.url),'utf8')))).join('\n');
const names=['runPopoverOperation','isPopoverOperationInFlight','isBrowserHideInFlight','observeBrowserHide','afterPopoverOperations'];
const install=name=>`(()=>{${source}\nwindow[${JSON.stringify(name)}]={${names.join(',')}};})()`;

await withTarget(async ({send,evaluate,waitFor,exceptions})=>{
  await evaluate(install('ledgerA'));
  await evaluate(install('ledgerB'));
  const basic=await evaluate(`(async()=>{
    const a=ledgerA,b=ledgerB,doc=document,rows=[];const settle=async()=>{await Promise.resolve();await Promise.resolve();};
    let immediate=0;a.afterPopoverOperations(doc,()=>immediate++);rows.push(['immediate',immediate===1]);
    const order=[];
    a.runPopoverOperation(doc,()=>{
      rows.push(['own active and shared',a.isPopoverOperationInFlight(doc)&&b.isPopoverOperationInFlight(doc)]);
      a.runPopoverOperation(doc,()=>{b.afterPopoverOperations(doc,()=>order.push('first'));});
      rows.push(['nested still active',a.isPopoverOperationInFlight(doc)]);
      b.afterPopoverOperations(doc,()=>order.push('second'));
      rows.push(['not synchronous',order.length===0]);
    });
    rows.push(['ended before replay',!a.isPopoverOperationInFlight(doc)&&order.length===0]);
    await settle();rows.push(['ordered copies',JSON.stringify(order)==='["first","second"]']);
    let afterThrow=0;
    try{a.runPopoverOperation(doc,()=>{a.afterPopoverOperations(doc,()=>afterThrow++);throw new Error('expected operation throw');});}catch(error){rows.push(['operation error preserved',error.message==='expected operation throw']);}
    rows.push(['finally clears own',!a.isPopoverOperationInFlight(doc)]);await settle();rows.push(['finally replays',afterThrow===1]);
    const node=doc.createElement('div');doc.body.append(node);let called=0;
    a.observeBrowserHide(node);b.observeBrowserHide(node);a.afterPopoverOperations(doc,()=>called++);
    rows.push(['browser distinct from own',a.isBrowserHideInFlight(doc)&&!a.isPopoverOperationInFlight(doc)]);
    await settle();rows.push(['browser holds replay',called===0]);
    node.dispatchEvent(new Event('toggle'));await settle();rows.push(['toggle once',!a.isBrowserHideInFlight(doc)&&called===1]);node.remove();
    const second=doc.createElement('div');doc.body.append(second);let postponed=0;
    a.runPopoverOperation(doc,()=>a.afterPopoverOperations(doc,()=>postponed++));
    a.observeBrowserHide(second);await settle();rows.push(['new operation postpones',postponed===0]);
    second.dispatchEvent(new Event('toggle'));await settle();rows.push(['postponed resumes',postponed===1]);second.remove();
    const absent=doc.createElement('div');doc.body.append(absent);let removed=0;
    a.observeBrowserHide(absent);absent.remove();a.afterPopoverOperations(doc,()=>removed++);await settle();rows.push(['removal waits task',removed===0]);
    await new Promise(resolve=>setTimeout(resolve,0));await settle();rows.push(['removal backstop',removed===1&&!a.isBrowserHideInFlight(doc)]);
    const overlap=doc.createElement('div');doc.body.append(overlap);let overlapDone=0;
    a.runPopoverOperation(doc,()=>{a.observeBrowserHide(overlap);a.afterPopoverOperations(doc,()=>overlapDone++);rows.push(['overlapping kinds',a.isPopoverOperationInFlight(doc)&&a.isBrowserHideInFlight(doc)]);});
    await settle();rows.push(['browser outlasts own',!a.isPopoverOperationInFlight(doc)&&a.isBrowserHideInFlight(doc)&&overlapDone===0]);
    overlap.dispatchEvent(new Event('toggle'));await settle();rows.push(['overlap completes once',overlapDone===1&&!a.isBrowserHideInFlight(doc)]);overlap.remove();
    const frame=doc.createElement('iframe');doc.body.append(frame);const other=frame.contentDocument;const foreign=other.createElement('div');other.body.append(foreign);
    a.observeBrowserHide(foreign);let current=0;a.afterPopoverOperations(doc,()=>current++);
    rows.push(['document isolation',current===1&&!a.isBrowserHideInFlight(doc)&&b.isBrowserHideInFlight(other)]);
    foreign.dispatchEvent(new Event('toggle'));await settle();rows.push(['foreign ended',!a.isBrowserHideInFlight(other)]);frame.remove();
    return rows;
  })()`);
  assert.equal(basic.length,21);
  assert.ok(basic.every(([,ok])=>ok),JSON.stringify(basic));

  // Fake only this blank-page helper's scheduler, as in the source unit tests.
  // No compiled application, browser process budget or production timer changes.
  const resources=await evaluate(`(()=>{
    const a=ledgerA,doc=document,oldSet=window.setTimeout,oldClear=window.clearTimeout;
    const timers=new Map();let sequence=0;const rows=[];
    window.setTimeout=callback=>{const id=++sequence;timers.set(id,callback);return id;};window.clearTimeout=id=>timers.delete(id);
    const first=doc.createElement('div'),second=doc.createElement('div');doc.body.append(first,second);
    let removed=0;const remove=second.removeEventListener;second.removeEventListener=function(...args){if(args[0]==='toggle')removed++;return remove.apply(this,args);};
    try{
      a.observeBrowserHide(first);a.observeBrowserHide(second);rows.push(['two backstops',timers.size===2]);
      first.dispatchEvent(new Event('toggle'));rows.push(['toggle clears loser',timers.size===1&&a.isBrowserHideInFlight(doc)]);
      const callbacks=[...timers.entries()];for(const [id,callback]of callbacks){timers.delete(id);callback();}
      rows.push(['task drops listener',removed===1&&!a.isBrowserHideInFlight(doc)&&timers.size===0]);
      a.observeBrowserHide(first);second.dispatchEvent(new Event('toggle'));rows.push(['late second toggle inert',a.isBrowserHideInFlight(doc)]);
      first.dispatchEvent(new Event('toggle'));first.dispatchEvent(new Event('toggle'));rows.push(['late first toggle inert',!a.isBrowserHideInFlight(doc)&&timers.size===0]);
      a.observeBrowserHide(second);for(const [id,callback]of [...timers.entries()]){timers.delete(id);callback();}rows.push(['no negative drift',!a.isBrowserHideInFlight(doc)]);
    }finally{window.setTimeout=oldSet;window.clearTimeout=oldClear;first.remove();second.remove();second.removeEventListener=remove;}
    const oldQueue=window.queueMicrotask,queued=[],calls=[];window.queueMicrotask=callback=>queued.push(callback);
    try{
      a.runPopoverOperation(doc,()=>{a.afterPopoverOperations(doc,()=>{calls.push('first');throw new Error('expected replay throw');});a.afterPopoverOperations(doc,()=>calls.push('second'));});
      rows.push(['one batch microtask',queued.length===1]);queued.shift()();rows.push(['separate callbacks',queued.length===2]);
      try{queued.shift()();}catch(error){rows.push(['replay error not swallowed',error.message==='expected replay throw']);}
      queued.shift()();rows.push(['later callback survives',JSON.stringify(calls)==='["first","second"]']);
    }finally{window.queueMicrotask=oldQueue;}
    return rows;
  })()`);
  assert.equal(resources.length,10);
  assert.ok(resources.every(([,ok])=>ok),JSON.stringify(resources));

  // A real native auto-popover close watcher, not a synthetic toggle event.
  await evaluate(`(()=>{
    const trigger=document.createElement('button');trigger.id='ledger-native-trigger';trigger.textContent='Open';
    const popup=document.createElement('div');popup.id='ledger-native-popup';popup.popover='auto';popup.innerHTML='<button id="ledger-native-child">Inside</button>';
    document.body.append(trigger,popup);window.nativeLedger={samples:[],replayed:0};
    popup.addEventListener('beforetoggle',event=>{if(event.newState==='closed'){ledgerA.observeBrowserHide(popup);nativeLedger.samples.push({trusted:event.isTrusted,own:ledgerA.isPopoverOperationInFlight(document),browser:ledgerA.isBrowserHideInFlight(document)});ledgerA.afterPopoverOperations(document,()=>nativeLedger.replayed++);}});
    trigger.focus();popup.showPopover({source:trigger});popup.querySelector('button').focus();
  })()`);
  await send('Page.bringToFront');
  await waitFor('document.hasFocus()');
  for(const type of ['keyDown','keyUp'])await send('Input.dispatchKeyEvent',{type,key:'Escape',code:'Escape',windowsVirtualKeyCode:27});
  await waitFor(`nativeLedger.replayed===1 && !document.getElementById('ledger-native-popup').matches(':popover-open')`);
  assert.deepEqual(await evaluate('nativeLedger.samples'),[{trusted:true,own:false,browser:true}]);
  assert.equal(await evaluate('ledgerA.isBrowserHideInFlight(document)'),false);

  // Actual compiled call sites share the same private realm slots with a
  // separately evaluated probe. This is not React or cross-realm interop.
  await send('Page.navigate',{url:process.env.LAYER_HOST_URL});
  await waitFor(`document.querySelector('[data-host-trigger="safe"]')`);
  await evaluate(install('ledgerA'));
  const card=name=>`document.querySelector('.astryx-hover-card[aria-label=${JSON.stringify(name+' preview')} ]')`;
  const trigger=name=>`document.querySelector('[data-host-trigger=${JSON.stringify(name)}]')`;
  const click=async expr=>{
    const p=await evaluate(`(()=>{const e=${expr};e.scrollIntoView({block:'center'});const r=e.getBoundingClientRect();return{x:r.x+r.width/2,y:r.y+r.height/2}})()`);
    for(const type of ['mousePressed','mouseReleased'])await send('Input.dispatchMouseEvent',{type,...p,button:'left',clickCount:1});
  };
  const watch=async name=>evaluate(`(()=>{
    const card=${card(name)};window.compiledLedger={samples:[],replays:[]};
    card.addEventListener('beforetoggle',event=>{
      compiledLedger.samples.push({state:event.newState,own:ledgerA.isPopoverOperationInFlight(document),browser:ledgerA.isBrowserHideInFlight(document),logical:card.dataset.open});
      if(ledgerA.isPopoverOperationInFlight(document)||ledgerA.isBrowserHideInFlight(document))ledgerA.afterPopoverOperations(document,()=>compiledLedger.replays.push({state:event.newState,own:ledgerA.isPopoverOperationInFlight(document),browser:ledgerA.isBrowserHideInFlight(document)}));
    });
  })()`);
  await watch('safe');
  await click(trigger('safe'));
  await waitFor(`${card('safe')}.matches(':popover-open') && compiledLedger.replays.length===1`);
  assert.deepEqual(await evaluate('compiledLedger.samples'),[{state:'open',own:true,browser:false,logical:'true'}]);
  assert.deepEqual(await evaluate('compiledLedger.replays'),[{state:'open',own:false,browser:false}]);
  await evaluate(`${card('safe')}.querySelector('button').focus()`);
  for(const type of ['keyDown','keyUp'])await send('Input.dispatchKeyEvent',{type,key:'Escape',code:'Escape',windowsVirtualKeyCode:27});
  await waitFor(`!${card('safe')}.matches(':popover-open') && compiledLedger.replays.length===2`);
  assert.deepEqual(await evaluate('compiledLedger.samples[1]'),{state:'closed',own:true,browser:false,logical:'false'});
  assert.deepEqual(await evaluate('compiledLedger.replays[1]'),{state:'closed',own:false,browser:false});
  await click(trigger('safe'));
  await waitFor(`${card('safe')}.matches(':popover-open')`);
  const beforeExternal=await evaluate('compiledLedger.replays.length');
  await evaluate(`${card('safe')}.hidePopover()`);
  await waitFor(`compiledLedger.replays.length===${beforeExternal+1} && !ledgerA.isBrowserHideInFlight(document)`);
  assert.deepEqual(await evaluate('compiledLedger.samples.at(-1)'),{state:'closed',own:false,browser:true,logical:'true'});

  await evaluate(`document.getElementById('host-managed-toggle').click()`);
  await waitFor(card('managed'));
  await watch('managed');
  await click(trigger('managed'));
  await waitFor(`${card('managed')}.matches(':popover-open')`);
  await evaluate(`window.removedLedgerCard=${card('managed')};document.getElementById('host-managed-toggle').click()`);
  await waitFor(`!removedLedgerCard.isConnected && !ledgerA.isPopoverOperationInFlight(document) && !ledgerA.isBrowserHideInFlight(document)`);
  assert.equal(await evaluate('compiledLedger.samples.some(row=>row.state===\'closed\'&&row.own)'),true,'owner cleanup hide is counted without retaining the component');
  assert.deepEqual(exceptions,[]);
  console.log('Popover ledger:21 source-order/document/copy cases,10 scheduler/resource/error cases, trusted native auto-hide and compiled HoverCard own/external/disposal accounting passed; reveal scheduling unchanged');
});
