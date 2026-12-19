import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';

assert.ok(process.env.DIALOG_LAYER_BOUNDARY_URL,'compiled Dialog example required');
const inventory=JSON.parse(await readFile(new URL('./fixtures/layer-click-boundary/source_events.json',import.meta.url),'utf8'));
const upstream=await readFile(new URL('./fixtures/layer-click-boundary/upstream.ts',import.meta.url));
assert.equal(inventory.pin,'476a3153417dbf75c565f7df05b0784e94ddd59e');
assert.equal(createHash('sha256').update(upstream).digest('hex'),'4cdce6e435c278b268fdd1870b57ab75d77db2249e0d6820108e5319a5f9ef28');
const sourceEvents=[...upstream.toString().split('const BOUNDARY_EVENTS = [')[1].split('] as const;')[0].matchAll(/'(on\w+)'/g)].map(match=>match[1]);
assert.deepEqual(inventory.source_events,sourceEvents);
const events=sourceEvents.map(name=>name==='onDoubleClick'?'dblclick':name.slice(2).toLowerCase());
assert.deepEqual(inventory.native_events,events);
assert.equal(events.length,21);

await withTarget(async ({send,evaluate,waitFor,exceptions})=>{
  await send('Page.navigate',{url:process.env.DIALOG_LAYER_BOUNDARY_URL});
  const root=`document.querySelector('[data-boundary-dialog]')`;
  const action=`document.getElementById('dialog-boundary-action')`;
  const logs=()=>evaluate(`JSON.parse(document.getElementById('dialog-boundary-log').textContent)`);
  const clear=async()=>{
    // Drain real hover changes caused by the previous modal/focus transition
    // before clearing; do not treat a late pointer event as a failed reset.
    await send('Input.dispatchMouseEvent',{type:'mouseMoved',x:0,y:0});
    await evaluate(`new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)))`);
    await evaluate(`document.getElementById('dialog-boundary-clear').click();window.dialogNative?.reset()`);
    try {
      await waitFor(`document.getElementById('dialog-boundary-log').textContent==='[]'`);
    } catch(error) {
      console.error('Clear diagnostic',await logs());
      throw error;
    }
  };
  const select=async(id,value)=>evaluate(`(()=>{const e=document.getElementById(${JSON.stringify(id)});e.value=${JSON.stringify(value)};e.dispatchEvent(new Event('change',{bubbles:true}));})()`);
  const click=async expression=>{
    const p=await evaluate(`(()=>{const e=${expression};e.scrollIntoView({block:'center'});const r=e.getBoundingClientRect();return{x:r.x+r.width/2,y:r.y+r.height/2}})()`);
    await send('Input.dispatchMouseEvent',{type:'mousePressed',...p,button:'left',clickCount:1});
    assert.equal(await evaluate(`document.elementFromPoint(${p.x},${p.y})===${expression}`),true,'fixture target must remain under the trusted press');
    await send('Input.dispatchMouseEvent',{type:'mouseReleased',...p,button:'left',clickCount:1});
  };
  const backdrop=async()=>{
    assert.equal(await evaluate(`(()=>{const r=${root}.getBoundingClientRect();return 2<r.left||2<r.top})()`),true,'known outside point');
    for(const type of ['mousePressed','mouseReleased'])await send('Input.dispatchMouseEvent',{type,x:2,y:2,button:'left',clickCount:1});
  };
  await waitFor(`${root}?.matches(':modal')`);
  await evaluate(`(()=>{
    const events=${JSON.stringify(events)},data={};
    for(const channel of ['capture','parent','document','window'])data[channel]=Object.fromEntries(events.map(event=>[event,[]]));
    const parent=document.getElementById('dialog-boundary-ancestor');
    for(const type of events){
      const listen=channel=>event=>{if(event.target.id==='dialog-boundary-action')data[channel][type].push({trusted:event.isTrusted,prevented:event.defaultPrevented});};
      parent.addEventListener(type,listen('capture'),true);parent.addEventListener(type,listen('parent'));
      document.addEventListener(type,listen('document'));window.addEventListener(type,listen('window'));
    }
    data.reset=()=>{for(const channel of ['capture','parent','document','window'])for(const type of events)data[channel][type]=[];};
    window.dialogNative=data;
  })()`);

  for(const mode of ['modal','inline']){
    console.log('Dialog boundary phase:',mode);
    if(mode==='inline'){
      await evaluate(`document.getElementById('dialog-boundary-reopen').click()`);
      await waitFor(`${root}.matches(':modal')`);
      await evaluate(`window.previousModal=${root}`);
      assert.equal(await evaluate('previousModal.matches(\':modal\')'),true,'switch begins with an active native modal');
      await select('dialog-boundary-mode','inline');
      await waitFor(`${root}?.tagName==='DIV' && !previousModal.isConnected && !previousModal.open`);
      assert.equal(await evaluate(`${root}.hasAttribute('data-astryx-layer-root')`),false,'inline preview is not automatically a modal boundary');
    }
    await clear();
    const dispatched=await evaluate(`(()=>{
      return ${JSON.stringify(events)}.map(type=>{
        const Constructor=type.startsWith('touch')?TouchEvent:type.includes('pointer')||type==='auxclick'?PointerEvent:MouseEvent;
        const event=new Constructor(type,{bubbles:true,cancelable:true,clientX:23,clientY:37});
        return ${action}.dispatchEvent(event)&&!event.defaultPrevented;
      });
    })()`);
    assert.ok(dispatched.every(Boolean),'boundary does not cancel synthetic defaults');
    await waitFor(`JSON.parse(document.getElementById('dialog-boundary-log').textContent).filter(line=>line.startsWith('root:')&&!line.startsWith('root:click-x')).length===21`);
    const lines=await logs();
    for(const event of events){
      const child=lines.filter(line=>line.startsWith(`child:${event}:`));
      const own=lines.filter(line=>line.startsWith(`root:${event}:`));
      const ancestor=lines.filter(line=>line.startsWith(`ancestor:${event}:`));
      assert.equal(child.length,1,`${mode}/${event}: child exactly once`);
      assert.equal(own.length,1,`${mode}/${event}: caller root exactly once`);
      assert.ok(own[0].includes('scope=true:propagates=true:default=true'),own[0]);
      assert.ok(lines.indexOf(child[0])<lines.indexOf(own[0]),'child before own root');
      assert.equal(ancestor.length,mode==='modal'?0:1,`${mode}/${event}: source propagation policy`);
      if(mode==='inline')assert.ok(lines.indexOf(own[0])<lines.indexOf(ancestor[0]),'inline own before ancestor');
    }
    assert.ok(lines.includes('root:click-x=23'),'ordinary typed mouse callback receives converted coordinates');
    const native=await evaluate(`(()=>{const d=dialogNative;return Object.fromEntries(['capture','parent','document','window'].map(channel=>[channel,${JSON.stringify(events)}.map(event=>d[channel][event])]));})()`);
    for(const channel of ['capture','parent','document','window'])assert.deepEqual(native[channel],events.map(()=>[{trusted:false,prevented:false}]),`${mode}: native ${channel} remains live`);

    await evaluate(`document.getElementById('dialog-boundary-revision').click()`);
    await waitFor(`document.getElementById('dialog-boundary-revision-value').textContent==='${mode==='modal'?1:2}'`);
    await clear();
    await click(action);
    try {
      await waitFor(`JSON.parse(document.getElementById('dialog-boundary-log').textContent).some(line=>line.startsWith('root:click:'))`);
    } catch(error) {
      console.error('Live callback diagnostic',mode,await evaluate(`(()=>{const e=${action},r=e.getBoundingClientRect();return {log:document.getElementById('dialog-boundary-log').textContent,hit:document.elementFromPoint(r.x+r.width/2,r.y+r.height/2)?.outerHTML,rect:{x:r.x,y:r.y,width:r.width,height:r.height},modals:[...document.querySelectorAll('dialog')].map(d=>({label:d.getAttribute('aria-label'),open:d.open,modal:d.matches(':modal')}))};})()`));
      throw error;
    }
    const live=await logs();
    assert.equal(live.filter(line=>line.startsWith('root:click:')).length,1);
    assert.ok(live.some(line=>line.startsWith(`root:click:v${mode==='modal'?1:2}:scope=true`)),'latest callback and original caller scope');
    const trusted=await evaluate(`(()=>{const d=dialogNative;return Object.fromEntries(['document','window'].map(channel=>[channel,['pointerdown','mousedown','pointerup','mouseup','click'].map(event=>d[channel][event])]));})()`);
    for(const channel of ['document','window'])assert.deepEqual(trusted[channel],Array.from({length:5},()=>[{trusted:true,prevented:false}]),`${mode}: trusted native ${channel}`);

    await click(`document.getElementById('dialog-boundary-link')`);
    await waitFor(`location.hash==='#dialog-boundary-navigation'`);
    await evaluate(`history.replaceState(null,'',location.pathname);document.getElementById('dialog-boundary-cancel').click()`);
    await clear();
    await click(`document.getElementById('dialog-boundary-link')`);
    assert.equal(await evaluate('location.hash'),'','caller default cancellation reaches the native link');
    await clear();
    await click(action);
    await waitFor(`dialogNative.document.click.length===1`);
    assert.deepEqual(await evaluate('dialogNative.document.click'),[{trusted:true,prevented:true}]);
    assert.deepEqual(await evaluate('dialogNative.window.click'),[{trusted:true,prevented:true}]);
    const cancelled=await logs();
    if(mode==='inline')assert.ok(cancelled.some(line=>line.startsWith('ancestor:click:')&&line.endsWith('default=false')),'inline ancestor sees caller cancellation without a propagation stop');
    await evaluate(`document.getElementById('dialog-boundary-cancel').click()`);

    if(mode==='modal'){
      await evaluate(`document.getElementById('dialog-boundary-open-nested').click()`);
      await waitFor(`document.querySelector('dialog[aria-label="Nested boundary"]').matches(':modal')`);
      await clear();
      await click(`document.getElementById('dialog-boundary-nested-action')`);
      await waitFor(`JSON.parse(document.getElementById('dialog-boundary-log').textContent).some(line=>line.startsWith('nested-root:click:'))`);
      const nested=await logs();
      assert.equal(nested.filter(line=>line.startsWith('nested-child:click:')).length,1);
      assert.equal(nested.filter(line=>line.startsWith('nested-root:click:')).length,1);
      assert.equal(nested.filter(line=>line.startsWith('root:click:')||line.startsWith('ancestor:click:')).length,0);
      assert.ok(nested.filter(line=>line.startsWith('nested-root:')&&!line.startsWith('nested-root:click-x')).every(line=>line.includes('scope=true')),JSON.stringify(nested));
      for(const type of ['keyDown','keyUp'])await send('Input.dispatchKeyEvent',{type,key:'Escape',code:'Escape',windowsVirtualKeyCode:27});
      await waitFor(`!document.querySelector('dialog[aria-label="Nested boundary"]').open && ${root}.matches(':modal')`);
      // Observe the locked web renderer's real JS-to-Rust send boundary. Do
      // not replace messages or invent a production acknowledgement protocol.
      await evaluate(`(()=>{
        if(!Array.isArray(globalThis.__channels))throw new Error('Expected locked Dioxus web eval channels');
        const audit={messages:[],restore:[]};
        globalThis.__channels.forEach((channel,id)=>{
          if(!channel||typeof channel.send!=='function')return;
          const descriptor=Object.getOwnPropertyDescriptor(channel,'send'),original=channel.send;
          const wrapped=function(data){audit.messages.push({id,data});return original.call(this,data);};
          channel.send=wrapped;
          audit.restore.push(()=>{if(channel.send===wrapped){if(descriptor)Object.defineProperty(channel,'send',descriptor);else delete channel.send;}});
        });
        if(!audit.restore.length)throw new Error('Expected live evaluator');
        window.dialogSendAudit=audit;
      })()`);
      for(const purpose of ['form','required','info']){
        await select('dialog-boundary-purpose',purpose);
        await waitFor(`${root}.dataset.purpose===${JSON.stringify(purpose)}`);
        const before=await evaluate(`Number(document.getElementById('dialog-boundary-close-requests').textContent)`);
        await clear();
        await evaluate('dialogSendAudit.messages=[]');
        await backdrop();
        await waitFor(`JSON.parse(document.getElementById('dialog-boundary-log').textContent).some(line=>line.startsWith('root:click:'))`);
        assert.deepEqual(await evaluate('dialogSendAudit.messages.map(message=>message.data)'),purpose==='info'?[true]:[],'actual backdrop decision sends exactly the permitted notification');
        if(purpose==='info')await waitFor(`Number(document.getElementById('dialog-boundary-close-requests').textContent)===${before+1}`);
        assert.equal(await evaluate(`Number(document.getElementById('dialog-boundary-close-requests').textContent)`),before+(purpose==='info'?1:0),'existing backdrop policy and controlled refusal');
        assert.equal(await evaluate(`${root}.matches(':modal')`),true);
        assert.equal((await logs()).filter(line=>line.startsWith('root:click:')).length,1,'backdrop still forwards caller exactly once');
      }
      await evaluate(`document.getElementById('dialog-boundary-cancel').click();document.getElementById('dialog-boundary-refuse').click()`);
      const before=await evaluate(`Number(document.getElementById('dialog-boundary-close-requests').textContent)`);
      await clear();
      await evaluate('dialogSendAudit.messages=[]');
      await backdrop();
      await waitFor(`!${root}.open`);
      assert.deepEqual(await evaluate('dialogSendAudit.messages.map(message=>message.data)'),[true]);
      assert.equal(await evaluate(`Number(document.getElementById('dialog-boundary-close-requests').textContent)`),before+1,'own cancellation does not erase an already-made native backdrop decision');
      await evaluate(`document.getElementById('dialog-boundary-cancel').click();dialogSendAudit.restore.forEach(restore=>restore())`);
    } else {
      await clear();
      await click(`document.getElementById('dialog-boundary-outside')`);
      await waitFor(`JSON.parse(document.getElementById('dialog-boundary-log').textContent).some(line=>line.startsWith('ancestor:click:'))`);
      assert.equal((await logs()).filter(line=>line.startsWith('root:click:')).length,0,'outside positive control bypasses no root');
    }
  }
  assert.equal(await evaluate(`document.querySelector('[data-invalid-dialog-value]').hasAttribute('onclick')`),false,'non-callback value is not emitted as an inline script handler');
  await click(`document.getElementById('dialog-boundary-invalid-action')`);
  assert.equal(await evaluate('window.invalidDialogCallbackRan===undefined'),true);
  assert.deepEqual(exceptions,[]);
  console.log('Dialog boundary:42 synthetic typed callback cases, original scope/live replacement, modal-only stop, inline bubbling, trusted native/default cancellation, nested root, backdrop/refusal/purpose and mode cleanup passed');
});
