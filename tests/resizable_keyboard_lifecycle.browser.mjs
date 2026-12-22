import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';
assert.ok(process.env.RESIZABLE_KEYBOARD_URL);
await withTarget(async({send,evaluate,waitFor,exceptions})=>{
  await send('Page.bringToFront');await send('Emulation.setFocusEmulationEnabled',{enabled:true});
  await send('Page.addScriptToEvaluateOnNewDocument',{source:`
    for(const name of ['snaps','collapse','unbounded'])localStorage.removeItem('astryx-resizable:keyboard-'+name);
    window.__keyboardWrites=[];window.__keyboardTimeline=[];window.__keyboardKeys=[];
    const set=Storage.prototype.setItem;
    Storage.prototype.setItem=function(key,value){if(key.startsWith('astryx-resizable:keyboard-')){window.__keyboardWrites.push({key,value:JSON.parse(value)});window.__keyboardTimeline.push({kind:'write',writes:window.__keyboardWrites.length});}return set.call(this,key,value);};
    window.addEventListener('resizable-keyboard-size',()=>window.__keyboardTimeline.push({kind:'size',writes:window.__keyboardWrites.length}));
    window.addEventListener('resizable-keyboard-collapse',()=>window.__keyboardTimeline.push({kind:'collapse',writes:window.__keyboardWrites.length}));
    document.addEventListener('keydown',event=>window.__keyboardKeys.push({key:event.key,trusted:event.isTrusted}));
  `});
  await send('Page.navigate',{url:process.env.RESIZABLE_KEYBOARD_URL});
  const value=id=>`document.getElementById('${id}')?.textContent`;
  const expect=(id,text)=>waitFor(`${value(id)} === ${JSON.stringify(String(text))}`);
  const frames=()=>evaluate('new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)))');
  await expect('snaps-value',300);await expect('collapse-value',100);await expect('unbounded-value',250);await expect('legacy-keyboard-value',100);await frames();
  const keys=[];
  const press=async(name,key,shift=false)=>{
    await evaluate(`document.querySelector('[aria-label="Keyboard ${name}"]').focus();true`);
    const code={ArrowRight:39,ArrowLeft:37,Home:36,End:35,Enter:13}[key];keys.push(key);
    await send('Input.dispatchKeyEvent',{type:'keyDown',key,code:key,windowsVirtualKeyCode:code,modifiers:shift?8:0});
    await send('Input.dispatchKeyEvent',{type:'keyUp',key,code:key,windowsVirtualKeyCode:code,modifiers:shift?8:0});
  };
  const traces={snaps:[],collapse:[],unbounded:[]};
  const step=async(name,key,expected,events,record,kinds,shift=false)=>{
    const before=await evaluate('({index:window.__keyboardTimeline.length,writes:window.__keyboardWrites.length})');
    await press(name,key,shift);await expect(name+'-value',expected);
    traces[name].push(...events);await expect(name+'-events',traces[name].join('|'));await frames();
    const timeline=await evaluate(`window.__keyboardTimeline.slice(${before.index})`);
    assert.deepEqual(timeline.map(item=>item.kind),kinds,`${name} ${key}`);
    const writeCount=kinds.filter(kind=>kind==='write').length;
    assert.equal(await evaluate('window.__keyboardWrites.length'),before.writes+writeCount);
    for(const item of timeline.filter(item=>item.kind!=='write'))assert.equal(item.writes,before.writes+(kinds[0]==='write'?1:0));
    if(record)assert.deepEqual(await evaluate('window.__keyboardWrites.at(-1).value'),record);
  };
  await step('snaps','ArrowRight',300,['s:300'],{size:300,isCollapsed:false},['size','write']);
  await step('snaps','Home',100,['s:100'],{size:100,isCollapsed:false},['size','write']);
  await step('snaps','End',300,['s:300'],{size:300,isCollapsed:false},['size','write']);
  await step('snaps','ArrowLeft',100,['s:100'],{size:100,isCollapsed:false},['size','write'],true);
  await step('snaps','ArrowLeft',100,['s:100'],{size:100,isCollapsed:false},['size','write']);
  await step('collapse','Home',0,['s:50','c:true','s:0'],{size:100,isCollapsed:true},['size','collapse','size','write']);
  await expect('collapse-collapsed',true);
  await step('collapse','Home',0,[],{size:100,isCollapsed:true},['write']);
  await step('collapse','ArrowLeft',0,[],null,[]);
  await step('collapse','ArrowRight',80,['c:false','s:80'],{size:80,isCollapsed:false},['collapse','size','write']);
  await step('collapse','ArrowLeft',0,['s:50','c:true','s:0'],{size:80,isCollapsed:true},['size','collapse','size','write'],true);
  // Enter stays the source's direct collapse/expand request, not a key-step save.
  await step('collapse','Enter',80,['c:false','s:80'],{size:80,isCollapsed:false},['write','collapse','size']);
  await step('unbounded','End',250,[],null,[]);
  await step('unbounded','Home',50,['s:50'],{size:50,isCollapsed:false},['size','write']);
  await press('legacy','Home');await expect('legacy-keyboard-value',0);await expect('legacy-keyboard-collapsed',true);
  await press('legacy','Enter');await expect('legacy-keyboard-value',100);await expect('legacy-keyboard-collapsed',false);
  const received=await evaluate('window.__keyboardKeys');assert.deepEqual(received.map(event=>event.key),keys);assert.ok(received.every(event=>event.trusted));
  assert.deepEqual(exceptions,[]);
  console.log('Resizable keyboard:15 trusted keys, zero-distance snaps/Shift/endpoints, move-before-collapse reports, one post-step save, collapsed no-op distinctions, direct Enter ordering and legacy restoration passed.');
});
