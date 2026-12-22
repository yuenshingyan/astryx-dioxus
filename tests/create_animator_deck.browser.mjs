import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';
assert.ok(process.env.CREATE_ANIMATOR_URL);
await withTarget(async({send,evaluate,waitFor,exceptions})=>{
  await send('Page.bringToFront');await send('Emulation.setFocusEmulationEnabled',{enabled:true});
  await send('Emulation.setTouchEmulationEnabled',{enabled:false});
  await send('Emulation.setEmulatedMedia',{features:[{name:'prefers-reduced-motion',value:'no-preference'}]});
  await send('Page.addScriptToEvaluateOnNewDocument',{source:`
    window.__deckInput=[];
    for(const type of ['pointerdown','pointermove','pointerup','pointercancel','keydown','click'])document.addEventListener(type,event=>{
      if(event.target.closest?.('#factory-deck-wrapper')||event.target.closest?.('#factory-exit'))window.__deckInput.push({type,trusted:event.isTrusted,pointerType:event.pointerType,key:event.key,t:event.timeStamp,x:event.clientX,y:event.clientY});
    },true);
  `});
  await send('Page.navigate',{url:process.env.CREATE_ANIMATOR_URL});await waitFor('Boolean(window.__animatorFactory)');
  const card='document.querySelector("#factory-table [role=img]")';
  const run=fn=>evaluate('('+fn.toString()+')()');
  const frames=()=>evaluate('new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)))');
  const name=expected=>waitFor(`${card}?.getAttribute('aria-label')===${JSON.stringify(expected)}`);
  const resting=()=>waitFor(`(()=>{const e=${card};return e&&e.getAnimations().length===0&&Math.abs(Number.parseFloat(getComputedStyle(e).translate)||0)<.001&&Number(getComputedStyle(e).opacity)===1})()`);
  const center=()=>evaluate(`(()=>{const r=${card}.getBoundingClientRect();return{x:r.x+r.width/2,y:r.y+r.height/2}})()`);
  const fresh=async()=>{await run(()=>{window.__animatorFactory.mountDeck();return true;});await name('Ace of spades');await resting();};
  const key=async(key,code,windowsVirtualKeyCode)=>{
    await send('Input.dispatchKeyEvent',{type:'keyDown',key,code,windowsVirtualKeyCode,...(key==='Enter'?{text:'\r',unmodifiedText:'\r'}:{})});
    await send('Input.dispatchKeyEvent',{type:'keyUp',key,code,windowsVirtualKeyCode});
  };
  // CDP supplies native trusted events with controlled timestamps. This tests
  // the source80ms release window/1000px/s threshold, not physical hand speed.
  let stamp=Date.now()/1000;
  const mouse=async(type,p,advance=.01)=>{
    stamp+=advance;
    await send('Input.dispatchMouseEvent',{type,...p,timestamp:stamp,button:type==='mouseMoved'?'none':'left',buttons:type==='mouseReleased'?0:1,clickCount:type==='mouseMoved'?0:1});
  };
  const drag=async(held=false)=>{
    const p=await center();await mouse('mousePressed',p);
    for(let i=1;i<=10;i++)await mouse('mouseMoved',{x:p.x+i*15,y:p.y});
    await mouse('mouseReleased',{x:p.x+150,y:p.y},held ? .6 : .01);
  };
  const look=[];
  for(const mode of ['light','dark']){
    await evaluate(`document.querySelector('main').style.colorScheme=${JSON.stringify(mode)};true`);await frames();
    look.push(await evaluate(`(()=>{const e=${card},s=getComputedStyle(e),root=document.querySelector('main'),probe=document.createElement('div');probe.style.borderRadius='var(--radius-container)';root.append(probe);const radiusToken=getComputedStyle(probe).borderRadius;probe.remove();return {mode:${JSON.stringify(mode)},name:e.getAttribute('aria-label'),width:s.width,height:s.height,radius:s.borderRadius,radiusToken,background:e.style.backgroundColor,color:e.style.color,font:e.style.font,tabindex:e.getAttribute('tabindex'),live:document.querySelector('#factory-table [aria-live]').getAttribute('aria-live')}})()`));
  }
  for(const item of look){assert.equal(item.name,'Ace of spades');assert.equal(item.width,'120px');assert.equal(item.height,'170px');assert.equal(item.radius,item.radiusToken);assert.equal(item.background,'var(--color-background-surface)');assert.equal(item.color,'var(--color-text-primary)');assert.ok(item.font.includes('40px'));assert.equal(item.tabindex,null);assert.equal(item.live,'polite');}
  await evaluate("document.querySelector('main').style.colorScheme='light';true");
  await send('Accessibility.enable');
  const documentNode=await send('DOM.getDocument');
  const cardNode=await send('DOM.querySelector',{nodeId:documentNode.root.nodeId,selector:'#factory-table [role=img]'});
  const ax=(await send('Accessibility.getPartialAXTree',{nodeId:cardNode.nodeId,fetchRelatives:false})).nodes[0];
  assert.equal(ax.role.value,'image');assert.equal(ax.name.value,'Ace of spades');
  // Hold REAL browser animations so discard guards are tested while exiting,
  // not after a machine-dependent timeout or a replacement animation engine.
  await evaluate("document.getElementById('factory-discard').focus();true");await key('Enter','Enter',13);
  const held=await evaluate(`(async()=>{const e=${card};window.__heldDeck=e.getAnimations();for(const a of window.__heldDeck)a.pause();await Promise.all(window.__heldDeck.map(a=>a.ready));return window.__heldDeck.length})()`);
  assert.ok(held>=1);await frames();await name('Ace of spades');
  assert.equal(await evaluate("document.querySelector('#factory-table [aria-live]').textContent"),'');
  await key('Enter','Enter',13);
  const p=await center();await mouse('mousePressed',p);await mouse('mouseMoved',{x:p.x+40,y:p.y});await mouse('mouseReleased',{x:p.x+40,y:p.y});
  assert.equal(await evaluate(`${card}.getAttribute('aria-label')`),'Ace of spades');
  await evaluate('window.__heldDeck.forEach(a=>a.finish());true');await name('King of hearts');await resting();
  assert.equal(await evaluate("document.querySelector('#factory-table [aria-live]').textContent"),'Ace of spades discarded');
  await fresh();await drag(true);await resting();await name('Ace of spades');
  assert.equal(await evaluate("document.querySelector('#factory-table [aria-live]').textContent"),'');
  await fresh();await drag(false);await name('King of hearts');await resting();
  assert.equal(await evaluate("document.querySelector('#factory-table [aria-live]').textContent"),'Ace of spades discarded');
  // A trusted browser pointercancel must return even after a moving drag.
  await fresh();await send('Emulation.setTouchEmulationEnabled',{enabled:true,maxTouchPoints:1});await frames();
  const touch=await center();
  await send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{...touch,id:1,radiusX:2,radiusY:2}]});
  await send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[{x:touch.x+100,y:touch.y,id:1,radiusX:2,radiusY:2}]});
  await send('Input.dispatchTouchEvent',{type:'touchCancel',touchPoints:[]});await resting();await name('Ace of spades');
  await send('Emulation.setTouchEmulationEnabled',{enabled:false});
  // Keyboard discard ends a held drag before subsequent captured movement.
  await fresh();const mid=await center();await mouse('mousePressed',mid);await mouse('mouseMoved',{x:mid.x+20,y:mid.y});
  await evaluate("document.getElementById('factory-discard').focus();true");await key('Enter','Enter',13);
  await mouse('mouseMoved',{x:mid.x+60,y:mid.y});await mouse('mouseReleased',{x:mid.x+60,y:mid.y});
  await name('King of hearts');await resting();
  assert.equal(await evaluate("document.querySelector('#factory-table [aria-live]').textContent"),'Ace of spades discarded');
  // Observe a real dealt-card mutation and hold its native fade-in. A press
  // pins only position; the actual opacity animation keeps its identity.
  await fresh();
  await evaluate(`(()=>{window.__fadeHeld=false;const e=${card};const observer=new MutationObserver(()=>{if(e.getAttribute('aria-label')!=='King of hearts')return;observer.disconnect();window.__fadeAnimations=e.getAnimations();window.__fadeOpacity=window.__fadeAnimations.find(a=>a.effect.getKeyframes().some(frame=>'opacity'in frame));for(const a of window.__fadeAnimations)a.pause();window.__fadeHeld=true;});observer.observe(e,{attributes:true,attributeFilter:['aria-label']});return true})()`);
  await evaluate("document.getElementById('factory-discard').focus();true");await key('Enter','Enter',13);await waitFor('window.__fadeHeld');await frames();
  assert.equal(await evaluate('Boolean(window.__fadeOpacity)'),true);
  const fade=await center();await mouse('mousePressed',fade);await mouse('mouseMoved',{x:fade.x+40,y:fade.y});
  assert.equal(await evaluate(`${card}.getAnimations().includes(window.__fadeOpacity)`),true);
  assert.ok(Math.abs(await evaluate(`Number.parseFloat(${card}.style.translate)`)-40)<.001);
  await mouse('mouseReleased',{x:fade.x+40,y:fade.y},.6);
  await evaluate('window.__fadeAnimations.forEach(a=>a.finish());true');await resting();
  // Additional caller-owned focus fixture, not a claim that the original
  // unfocusable card implements generic descendant-focus transfer.
  await run(()=>{
    const box=document.getElementById('factory-exit'),original=box.animate;
    window.__exitFocus=[];
    box.animate=function(...args){window.__exitFocus.push({controlHasFocus:document.activeElement===document.getElementById('factory-exit-control'),connected:box.isConnected});return original.apply(this,args);};
    document.getElementById('factory-exit-descendant').focus();return true;
  });
  await key('Delete','Delete',46);await waitFor("document.getElementById('factory-exit-status').textContent==='Example removed'");
  assert.equal(await evaluate("document.activeElement.id"),'factory-exit-control');assert.equal(await evaluate("document.getElementById('factory-exit')"),null);
  const focus=await evaluate('window.__exitFocus');assert.ok(focus.length>0);assert.ok(focus.every(item=>item.controlHasFocus&&item.connected));
  await run(()=>{window.__animatorFactory.unmountDeck();return true;});assert.equal(await evaluate("document.getElementById('factory-table').children.length"),0);
  await evaluate("document.getElementById('factory-discard').focus();true");await key('Enter','Enter',13);await frames();assert.equal(await evaluate("document.getElementById('factory-table').children.length"),0);
  await fresh();await name('Ace of spades');
  const input=await evaluate('window.__deckInput');assert.ok(input.length>20);assert.ok(input.every(event=>event.trusted));assert.ok(input.some(event=>event.type==='pointercancel'));assert.ok(input.some(event=>event.key==='Delete'));
  await run(()=>{window.__animatorFactory.cleanup();return true;});assert.equal(await evaluate('document.getAnimations().length'),0);assert.deepEqual(exceptions,[]);
  console.log('Native animator deck: original token/AX names, trusted controlled-timestamp held/flick/cancel input, one-discard guard, keyboard interruption, real fade-in ownership, caller focus-before-removal and cleanup/remount passed. Physical velocity/AT speech/original React paint not claimed. '+JSON.stringify({trustedEvents:input.length,look,focus}));
});
