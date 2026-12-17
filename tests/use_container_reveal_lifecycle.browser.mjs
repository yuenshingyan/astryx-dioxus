import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';
import {checkContainerRevealTemplate} from './use_container_reveal.browser.mjs';

assert.ok(process.env.CONTAINER_REVEAL_URL,'CONTAINER_REVEAL_URL is required');
await withTarget(async t => {
  const {send,evaluate,pause,waitFor}=t;
  console.log('useContainerReveal lifecycle engine:',t.browser.Browser);
  await send('Page.navigate',{url:process.env.CONTAINER_REVEAL_URL});
  await waitFor(`document.querySelector('#reveal-probes') && document.querySelectorAll('#reveal-flat-list > div').length === 500`);
  await checkContainerRevealTemplate(t);
  const raf=()=>evaluate('new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))');
  const outside=async()=>{await evaluate('document.activeElement.blur()');await send('Input.dispatchMouseEvent',{type:'mouseMoved',x:0,y:0});await raf();};
  const point=selector=>evaluate(`(()=>{const e=document.querySelector(${JSON.stringify(selector)});e.scrollIntoView({block:'center',behavior:'instant'});const b=e.getBoundingClientRect();return {x:b.x+b.width/2,y:b.y+b.height/2};})()`);
  const move=async selector=>{await send('Input.dispatchMouseEvent',{type:'mouseMoved',...await point(selector)});await raf();};
  const click=async id=>{
    // Leaving a collapsing hover row can move the scrolled toolbar. Settle that
    // layout change before measuring the native click, rather than retrying it.
    await send('Input.dispatchMouseEvent',{type:'mouseMoved',x:0,y:0});await raf();
    const p=await point('#'+id);
    await evaluate(`window.__revealControlClick=null;document.addEventListener('click',e=>{window.__revealControlClick={id:e.target.id,trusted:e.isTrusted}},{once:true,capture:true})`);
    await send('Input.dispatchMouseEvent',{type:'mouseMoved',...p});await send('Input.dispatchMouseEvent',{type:'mousePressed',button:'left',clickCount:1,...p});await send('Input.dispatchMouseEvent',{type:'mouseReleased',button:'left',clickCount:1,...p});await raf();
    assert.deepEqual(await evaluate('window.__revealControlClick'),{id,trusted:true},'native control click must hit its intended owner');
  };
  const key=async(key,code=key,modifiers=0)=>{await send('Input.dispatchKeyEvent',{type:'keyDown',key,code,modifiers});await send('Input.dispatchKeyEvent',{type:'keyUp',key,code,modifiers});};
  const state=id=>evaluate(`(()=>{const e=document.getElementById(${JSON.stringify(id)});const c=document.getElementById(${JSON.stringify(id+'-content')});const s=getComputedStyle(c);return {opacity:Number(s.opacity),position:s.position,height:e.getBoundingClientRect().height,renders:e.dataset.renderCount,delay:s.transitionDelay,duration:s.transitionDuration,classes:e.className,inline:e.style.getPropertyValue('--_hover-delay')};})()`);
  const visible=(id,value)=>waitFor(`Number(getComputedStyle(document.getElementById(${JSON.stringify(id+'-content')})).opacity) === ${value}`);
  const focus=async id=>{await evaluate(`document.getElementById(${JSON.stringify(id)}).focus()`);await raf();};
  const modes=['reveal-natural','reveal-inverted','reveal-preserved','reveal-inverted-preserved'];
  const live=['reveal-live','reveal-live-preserved','reveal-live-inverted','reveal-live-inverted-preserved'];
  const keyControl=async id=>{
    await evaluate(`document.getElementById(${JSON.stringify(id)}).focus({preventScroll:true});window.__revealControlClick=null;document.addEventListener('click',e=>{window.__revealControlClick={id:e.target.id,trusted:e.isTrusted}},{once:true,capture:true})`);
    await key(' ','Space');await raf();
    assert.deepEqual(await evaluate('window.__revealControlClick'),{id,trusted:true});
  };
  await outside();
  assert.equal(await evaluate(`matchMedia('(hover:hover)').matches`),true,'positive fine-pointer prerequisite');
  assert.equal(await evaluate(`matchMedia('(pointer:coarse)').matches`),false);
  for(const id of modes) {
    const inverted=id.includes('inverted'),preserved=id.includes('preserved');
    const before=await state(id);assert.equal(before.opacity,inverted?1:0,id);
    assert.equal(before.position,(!inverted&&!preserved)?'absolute':'static',id);
    await move('#'+id+' > span:first-child');
    await visible(id,inverted?0:1);
    const after=await state(id);assert.equal(after.position,'static',id);
    assert.equal(after.renders,before.renders,'CSS hover must not rerender its caller');
    if(preserved||inverted) assert.equal(after.height,before.height,id+' reserves layout');
    else assert.ok(after.height>before.height,id+' returns revealed content to flow');
    await outside();await visible(id,inverted?1:0);
  }
  assert.equal((await state('reveal-active')).opacity,1,'active ignores its 1s dwell');
  assert.equal((await state('reveal-disabled')).opacity,1,'disabled ignores hidden/inactive/dwell');
  assert.equal((await state('reveal-outside')).opacity,1,'outside-container fallback is visible');
  assert.equal((await state('reveal-overlay')).position,'absolute','preserved content retains caller positioning');
  const overlayHeight=(await state('reveal-overlay')).height;
  await move('#reveal-overlay');await visible('reveal-overlay',1);
  assert.equal((await state('reveal-overlay')).position,'absolute');assert.equal((await state('reveal-overlay')).height,overlayHeight);
  assert.equal(await evaluate(`document.querySelectorAll('#reveal-overlay .astryx-thumbnail').length`),1,'actual Thumbnail consumer');
  for(const [id,result] of [['reveal-overlay-copy','Copy media'],['reveal-overlay-remove','Remove media']]) {
    await click(id);await waitFor(`document.getElementById('reveal-overlay-action').textContent===${JSON.stringify(result)}`);
  }
  await outside();

  // Start focus programmatically, then use actual browser Tab to enter hidden content.
  const focusRenders=(await state('reveal-natural')).renders;
  await focus('reveal-before');await key('Tab');
  await waitFor(`document.activeElement.id === 'reveal-natural-action'`);await visible('reveal-natural',1);
  assert.equal((await state('reveal-natural')).renders,focusRenders,'CSS focus must not rerender its caller');
  await key('Tab','Tab',8);await waitFor(`document.activeElement.id === 'reveal-before'`);await visible('reveal-natural',0);
  await outside();
  await move('#reveal-inactive > span:first-child');assert.equal((await state('reveal-inactive')).opacity,0);
  await focus('reveal-inactive-action');await visible('reveal-inactive',1);await outside();await visible('reveal-inactive',0);

  for(const id of ['reveal-native-disabled','reveal-aria-disabled']) {
    await move('#'+id);
    assert.equal(await evaluate(`document.getElementById(${JSON.stringify(id)}).matches(':hover')`),true,'positive hover prerequisite');
    assert.equal((await state(id)).opacity,0,'DOM disabled guards natural hover');
    await outside();
  }
  assert.equal(await evaluate(`document.getElementById('reveal-native-disabled').disabled`),true);
  await focus('reveal-aria-disabled-action');await visible('reveal-aria-disabled',1);await outside();
  assert.equal((await state('reveal-native-active')).opacity,1,'forced state matches source even on native-disabled host');
  await move('#reveal-inverted > span:first-child');await visible('reveal-inverted',0);
  await evaluate(`document.getElementById('reveal-inverted-action').focus({preventScroll:true})`);await raf();
  assert.equal((await state('reveal-inverted')).opacity,0,'pinned conceal follows hover alone; focus does not cancel it');await outside();

  await move('#reveal-outer-target');await pause(220);
  await visible('reveal-outer',1);assert.equal((await state('reveal-inner')).opacity,0,'nested rest shadows active ancestor');
  assert.equal(await evaluate(`getComputedStyle(document.getElementById('reveal-inner')).getPropertyValue('--_hover-delay').trim()`),'0s','nested dwell resets');
  await move('#reveal-inner > span:first-child');await visible('reveal-inner',1);
  await outside();await focus('reveal-outer-action');assert.equal((await state('reveal-inner')).opacity,0,'outer focus does not leak inward');
  await focus('reveal-inner-action');await visible('reveal-inner',1);await outside();

  // Reduced motion removes fading but preserves pointer intent timing.
  for(const id of live) {
    const inverted=id.includes('inverted');
    await move('#'+id+' > span:first-child');await pause(40);assert.equal((await state(id)).opacity,inverted?1:0,'dwell gates every content mode');
    await pause(170);await visible(id,inverted?0:1);await outside();
  }
  await move('#reveal-live > span:first-child');await pause(35);
  assert.equal((await state('reveal-live')).opacity,0);
  const pendingFocusRenders=(await state('reveal-live')).renders;
  await evaluate(`document.getElementById('reveal-live-action').focus({preventScroll:true})`);await raf();
  await visible('reveal-live',1);assert.equal((await state('reveal-live')).delay,'0s, 0s');
  assert.equal((await state('reveal-live')).renders,pendingFocusRenders);await outside();
  const liveBefore=await state('reveal-live');
  assert.equal(liveBefore.duration,'0s, 0s');assert.equal(liveBefore.opacity,0);
  await move('#reveal-live > span:first-child');await pause(45);
  const during=await state('reveal-live');assert.equal(during.opacity,0);assert.equal(during.position,'absolute');assert.equal(during.delay,'0.18s, 0.18s');
  await pause(170);await visible('reveal-live',1);assert.equal((await state('reveal-live')).renders,liveBefore.renders);
  await outside();await visible('reveal-live',0);
  await move('#reveal-live > span:first-child');await pause(35);await outside();await pause(210);assert.equal((await state('reveal-live')).opacity,0,'short sweep never opens after exit');
  await click('reveal-delay-zero');await outside();await move('#reveal-live > span:first-child');await visible('reveal-live',1);console.log('Zero-delay diagnostic:',JSON.stringify({probe:await state('reveal-live'),controls:await evaluate(`Object.fromEntries([...document.getElementById('container-reveal-diagnostics').attributes].map(a=>[a.name,a.value]))`)}));assert.equal((await state('reveal-live')).inline,'');
  await keyControl('reveal-delay-dwell');
  assert.equal(await evaluate(`document.getElementById('reveal-live').matches(':hover')`),true);
  assert.equal((await state('reveal-live')).inline,'180ms');assert.equal((await state('reveal-live')).opacity,1,'restoring dwell does not conceal already-visible content');
  await keyControl('reveal-state-inactive');assert.equal((await state('reveal-live')).opacity,0);assert.equal(await evaluate(`document.getElementById('reveal-live').matches(':hover')`),true);
  await keyControl('reveal-state-active');await visible('reveal-live',1);
  await keyControl('reveal-visibility-hidden');await visible('reveal-live',0);
  await keyControl('reveal-visibility-shown');await visible('reveal-live',1);
  await keyControl('reveal-visibility-natural');await keyControl('reveal-state-natural');await keyControl('reveal-delay-zero');
  await outside();await click('reveal-state-inactive');await outside();await move('#reveal-live > span:first-child');assert.equal((await state('reveal-live')).opacity,0);
  await outside();await click('reveal-visibility-shown');await outside();
  for(const id of live) {assert.equal((await state(id)).opacity,1);assert.equal((await state(id)).position,'static');}
  await click('reveal-state-active');await click('reveal-visibility-hidden');await outside();
  for(const id of live) {
    assert.equal((await state(id)).opacity,0,id+' hidden wins over direction/state');
    await focus(id+'-action');await visible(id,1);assert.equal((await state(id)).position,'static');await outside();await visible(id,0);
  }
  await click('reveal-toggle-enabled');await outside();
  for(const id of live) {const s=await state(id);assert.equal(s.opacity,1);assert.equal(s.position,'static');assert.equal(s.classes,'');assert.equal(s.inline,'');}
  await click('reveal-toggle-enabled');await outside();for(const id of live) await visible(id,0);
  await click('reveal-visibility-natural');await click('reveal-state-natural');await outside();

  // Inspect the actual primary pointer branch, not an assumed any-pointer alias.
  const css=await evaluate(`(()=>{const media=[];const walk=rules=>{for(const rule of rules){if(rule instanceof CSSMediaRule&&rule.cssText.includes('--_reveal-opacity'))media.push(rule.conditionText);if(rule.cssRules)walk(rule.cssRules);}};for(const sheet of document.styleSheets)walk(sheet.cssRules);return media;})()`);
  assert.ok(css.includes('(pointer: coarse)'));assert.ok(css.every(query=>!query.includes('any-pointer')));
  await send('Emulation.setTouchEmulationEnabled',{enabled:true,maxTouchPoints:1});
  await waitFor(`matchMedia('(pointer:coarse)').matches`);await outside();
  assert.equal(await evaluate(`matchMedia('(hover:hover)').matches`),false,'coarse emulation prerequisite, not a physical-device claim');
  for(const id of ['reveal-natural','reveal-preserved','reveal-inactive','reveal-live']) {await visible(id,1);assert.equal((await state(id)).position,'static');}
  for(const id of ['reveal-inverted','reveal-inverted-preserved']) await visible(id,1);
  await keyControl('reveal-state-active');
  for(const id of ['reveal-live-inverted','reveal-live-inverted-preserved']) await visible(id,0);
  for(const id of ['reveal-live','reveal-live-preserved']) await visible(id,1);
  await keyControl('reveal-state-natural');
  await send('Emulation.setTouchEmulationEnabled',{enabled:false});await waitFor(`matchMedia('(hover:hover)').matches`);await outside();await visible('reveal-natural',0);

  await send('Emulation.setEmulatedMedia',{features:[{name:'prefers-reduced-motion',value:'no-preference'}]});
  await move('#reveal-natural > span:first-child');await visible('reveal-natural',1);
  const fastSeconds=await evaluate(`(()=>{const value=getComputedStyle(document.getElementById('reveal-natural')).getPropertyValue('--duration-fast').trim();return parseFloat(value)/(value.endsWith('ms')?1000:1);})()`);
  const flowing=await state('reveal-natural');assert.equal(flowing.duration,`${fastSeconds}s, 0s`);
  await evaluate(`window.__revealExit=null;document.getElementById('reveal-natural-content').addEventListener('transitionend',e=>{if(e.propertyName==='opacity')window.__revealExit=e.elapsedTime;},{once:true})`);
  await send('Input.dispatchMouseEvent',{type:'mouseMoved',x:0,y:0});await pause(25);
  const exiting=await state('reveal-natural');assert.equal(exiting.position,'static','exit retains flow until fade ends');assert.ok(exiting.opacity>0&&exiting.opacity<1,'real fade is in flight');
  await waitFor(`window.__revealExit !== null`);assert.equal(await evaluate('window.__revealExit'),fastSeconds);await visible('reveal-natural',0);assert.equal((await state('reveal-natural')).position,'absolute');
  await send('Emulation.setEmulatedMedia',{features:[{name:'prefers-reduced-motion',value:'reduce'}]});
  await outside();await move('#reveal-natural > span:first-child');await visible('reveal-natural',1);
  await evaluate(`window.__oldReveal=document.getElementById('reveal-natural')`);
  await click('reveal-toggle-mount');await waitFor(`!document.querySelector('#reveal-probes')`);
  assert.equal(await evaluate('window.__oldReveal.isConnected'),false);
  await outside();await click('reveal-toggle-mount');await outside();
  await waitFor(`document.querySelectorAll('#reveal-flat-list > div').length===500`);await visible('reveal-natural',0);
  assert.equal(await evaluate(`window.__oldReveal===document.getElementById('reveal-natural')`),false);
  assert.deepEqual(t.exceptions,[]);
  console.log('useContainerReveal: live options, layout, nested isolation, dwell/sweep, native Tab, focus guards, coarse primary pointer, reduced motion, exit sequencing, 500 rows and remount passed');
});
