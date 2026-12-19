import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {withTarget} from './card_metrics.mjs';

assert.ok(process.env.LAYER_CLICK_BOUNDARY_URL,'compiled boundary example required');
const fixture=JSON.parse(await readFile(new URL('./fixtures/layer-click-boundary/source_events.json',import.meta.url),'utf8'));
const upstream=await readFile(new URL('./fixtures/layer-click-boundary/upstream.ts',import.meta.url));
const expectedHash='4cdce6e435c278b268fdd1870b57ab75d77db2249e0d6820108e5319a5f9ef28';
assert.equal(fixture.pin,'476a3153417dbf75c565f7df05b0784e94ddd59e');
assert.equal(fixture.path,'packages/core/src/Layer/layerClickBoundary.ts');
assert.equal(fixture.sha256,expectedHash);
assert.equal(createHash('sha256').update(upstream).digest('hex'),expectedHash,'immutable pinned upstream bytes');
const sourceEvents=[...upstream.toString().split('const BOUNDARY_EVENTS = [')[1].split('] as const;')[0].matchAll(/'(on\w+)'/g)].map(match=>match[1]);
assert.equal(sourceEvents.length,21);
assert.deepEqual(fixture.source_events,sourceEvents,'inventory must retain the exact pinned source order');
const events=sourceEvents.map(name=>name==='onDoubleClick'?'dblclick':name.slice(2).toLowerCase());
assert.deepEqual(fixture.native_events,events,'native aliases must derive from the pinned source events');
await withTarget(async ({send,evaluate,waitFor,exceptions})=>{
  await send('Page.navigate',{url:process.env.LAYER_CLICK_BOUNDARY_URL});
  await waitFor(`document.querySelector('[data-boundary-trigger="inline"]')`);
  const query=(attr,name)=>`document.querySelector('[data-boundary-${attr}=${JSON.stringify(name)}]')`;
  const card=name=>`document.querySelector('.astryx-hover-card[aria-label=${JSON.stringify(name+' boundary')} ]')`;
  const counts=(attr,name)=>`JSON.parse(${query(attr,name)}.textContent)`;
  const click=async expression=>{
    const point=await evaluate(`(()=>{const e=${expression};e.scrollIntoView({block:'center'});const r=e.getBoundingClientRect();return{x:r.x+r.width/2,y:r.y+r.height/2}})()`);
    for(const type of ['mousePressed','mouseReleased'])await send('Input.dispatchMouseEvent',{type,...point,button:'left',clickCount:1});
  };
  const open=async name=>{
    await evaluate(`${query('trigger',name)}.click()`);
    await waitFor(`${card(name)}?.matches(':popover-open')`);
  };
  const reset=async name=>{
    await evaluate(`${query('reset',name)}.click(); window.boundaryNative?.[${JSON.stringify(name)}]?.reset()`);
    await waitFor(`${counts('parents',name)}.every(value=>value===0) && ${counts('children',name)}.every(value=>value===0)`);
  };
  const install=async name=>evaluate(`(()=>{
    const name=${JSON.stringify(name)},events=${JSON.stringify(events)},parent=${query('parent',name)},target=${query('action',name)};
    window.boundaryNative??={};const data={};
    for(const channel of ['capture','parent','document','window'])data[channel]=Object.fromEntries(events.map(event=>[event,[]]));
    for(const event of events){
      const observe=channel=>e=>{if(e.target===target)data[channel][event].push({trusted:e.isTrusted,prevented:e.defaultPrevented});};
      parent.addEventListener(event,observe('capture'),true);parent.addEventListener(event,observe('parent'));
      document.addEventListener(event,observe('document'));window.addEventListener(event,observe('window'));
    }
    data.reset=()=>{for(const channel of ['capture','parent','document','window'])for(const event of events)data[channel][event]=[];};
    boundaryNative[name]=data;
  })()`);

  for(const name of ['inline','corrective','nested','selectable']){
    if(name==='nested'){
      await evaluate(`document.querySelector('[data-boundary-outer]').click()`);
      await waitFor(`document.querySelector('.astryx-hover-card[aria-label="Boundary outer"]').matches(':popover-open')`);
    }
    await open(name);
    if(name==='corrective')assert.equal(await evaluate(`${card(name)}.parentElement===${query('parent',name)}`),true,'actual corrective placement');
    await install(name);
    await reset(name);
    const outerBefore=await evaluate(`document.getElementById('boundary-outer-count').textContent`);
    const captureBefore=await evaluate(`Number(document.getElementById('boundary-selectable-calls').textContent)`);
    const dispatched=await evaluate(`(()=>{
      const target=${query('action',name)};
      return ${JSON.stringify(events)}.map(type=>{
        const options={bubbles:true,cancelable:true};
        const EventType=type.startsWith('touch')?TouchEvent:type.includes('pointer')||type==='auxclick'?PointerEvent:MouseEvent;
        const event=new EventType(type,options);const accepted=target.dispatchEvent(event);
        return {type,accepted,prevented:event.defaultPrevented};
      });
    })()`);
    assert.ok(dispatched.every(row=>row.accepted&&!row.prevented),JSON.stringify(dispatched));
    await waitFor(`${counts('children',name)}.every(value=>value===1)`);
    assert.deepEqual(await evaluate(counts('parents',name)),events.map(()=>0),`${name}: framework ancestor must not receive the21 press events`);
    const native=await evaluate(`(()=>{const d=boundaryNative[${JSON.stringify(name)}];return Object.fromEntries(['capture','parent','document','window'].map(channel=>[channel,${JSON.stringify(events)}.map(event=>d[channel][event])]));})()`);
    for(const channel of ['capture','parent','document','window'])assert.deepEqual(native[channel],events.map(()=>[{trusted:false,prevented:false}]),`${name}: synthetic inventory reaches native ${channel}`);
    if(name==='nested')assert.equal(await evaluate(`document.getElementById('boundary-outer-count').textContent`),outerBefore,'nested press stops before the outer content handler');
    if(name==='selectable'){
      assert.equal(await evaluate(`Number(document.getElementById('boundary-selectable-calls').textContent)`),captureBefore+1,'SelectableCard capture calls its owner exactly once despite the bubble boundary');
      assert.equal(await evaluate(`document.getElementById('boundary-selectable-changes').textContent`),'0','layer presses do not toggle the option');
    }

    await evaluate(`${query('action',name)}.dispatchEvent(new KeyboardEvent('keydown',{key:'F2',bubbles:true}));${query('action',name)}.dispatchEvent(new WheelEvent('wheel',{bubbles:true,deltaY:1}))`);
    await waitFor(`${query('keys',name)}.textContent==='1' && ${query('wheels',name)}.textContent==='1'`);
    await open(name);
    await reset(name);
    await click(query('action',name));
    await waitFor(`${counts('children',name)}[0]===1`);
    assert.deepEqual(await evaluate(counts('parents',name)),events.map(()=>0),'trusted press does not reach framework ancestor');
    const trusted=await evaluate(`(()=>{const d=boundaryNative[${JSON.stringify(name)}];return Object.fromEntries(['parent','document','window'].map(channel=>[channel,['pointerdown','mousedown','pointerup','mouseup','click'].map(event=>d[channel][event])]));})()`);
    for(const channel of ['parent','document','window'])assert.deepEqual(trusted[channel],Array.from({length:5},()=>[{trusted:true,prevented:false}]),`trusted native ${channel} remains live`);
    await click(query('link',name));
    await waitFor(`location.hash==='#boundary-navigation'`);
    await evaluate(`history.replaceState(null,'',location.pathname)`);
    await reset(name);
    await click(query('outside',name));
    await waitFor(`${counts('parents',name)}[0]===1`);
    assert.equal(await evaluate(`${counts('children',name)}[0]`),0,'outside positive control is not globally suppressed');
  }
  assert.deepEqual(exceptions,[]);
  console.log('Layer boundary:21 synthetic press events across inline/corrective/nested/SelectableCard compiled HoverCards; native capture/parent/document/window remain live; trusted input/default link action and keyboard/wheel positive controls passed');
});
