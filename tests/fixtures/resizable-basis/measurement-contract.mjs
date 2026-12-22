import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {runInNewContext} from 'node:vm';

const shared=readFileSync(new URL('../../../src/utils/shared_resize_observer.js',import.meta.url),'utf8');
const model=readFileSync(new URL('../../../src/resizable/resizable_model.js',import.meta.url),'utf8');
const controller=readFileSync(new URL('../../../src/resizable/measure_resize_basis.js',import.meta.url),'utf8');
const referenceBytes=readFileSync(new URL('./reference.mjs',import.meta.url));
const provenance=JSON.parse(readFileSync(new URL('./source.json',import.meta.url),'utf8'));
assert.equal(createHash('sha256').update(referenceBytes).digest('hex'),provenance.reference_fixture_sha256);
const reference=referenceBytes.toString('utf8').replaceAll('export function','function');

function environment(has_observer=true) {
  const observers=[],mutations=[],listeners=new Map(),ids=new Map();
  class Observer {
    constructor(callback){this.callback=callback;this.elements=new Set();this.disconnects=0;observers.push(this);}
    observe(element){this.elements.add(element);}
    unobserve(element){this.elements.delete(element);}
    disconnect(){this.disconnects++;this.elements.clear();}
    deliver(element,inlineSize,blockSize){this.callback([{target:element,contentBoxSize:[{inlineSize,blockSize}]}]);}
  }
  class Mutation {
    constructor(callback){this.callback=callback;this.is_active=true;mutations.push(this);}
    observe(_root,options){assert.deepEqual([...options.attributeFilter],['id']);}
    disconnect(){this.is_active=false;}
  }
  const window={innerWidth:1200,innerHeight:900,getComputedStyle:element=>element.padding,
    ResizeObserver:has_observer?Observer:undefined,
    addEventListener:(type,callback)=>{if(!listeners.has(type))listeners.set(type,new Set());listeners.get(type).add(callback);},
    removeEventListener:(type,callback)=>listeners.get(type)?.delete(callback)};
  const document={defaultView:window,documentElement:{},getElementById:id=>ids.get(id)??null};
  const context={window,document,MutationObserver:Mutation,queueMicrotask};
  const element=(width=200,height=130,padding={paddingLeft:'20px',paddingRight:'30px',paddingTop:'10px',paddingBottom:'20px'})=>({clientWidth:width,clientHeight:height,padding,ownerDocument:document});
  const mutate=()=>mutations.filter(item=>item.is_active).forEach(item=>item.callback([]));
  return {observers,mutations,listeners,ids,window,document,context,element,mutate};
}

async function start(env,id,is_vertical) {
  const messages=[];let stop;let markReady;let count=0;
  const stopped=new Promise(resolve=>{stop=resolve;});
  const ready=new Promise(resolve=>{markReady=resolve;});
  const dioxus={recv:()=>{if(count++===0)return Promise.resolve([id,is_vertical]);markReady();return stopped;},send:value=>messages.push(value)};
  const task=runInNewContext(`(async()=>{${shared}\n${model}\n${controller}\n})()`,{...env.context,dioxus});
  await ready;
  return {messages,stop:async()=>{stop();await task;}};
}

export async function verifyMeasurementContract() {
  const env=environment();const measure=runInNewContext(model+';measureContentBox',env.context);
  const original=runInNewContext(reference+';referenceMeasureContentBox',env.context);
  const target=env.element();
  for(const [is_vertical,entry,expected] of [
    [false,undefined,150],[true,undefined,100],
    [false,{contentBoxSize:[{inlineSize:40.25,blockSize:250.5}]},40.25],
    [true,{contentBoxSize:[{inlineSize:40.25,blockSize:250.5}]},250.5],
    [false,{contentBoxSize:[]},150],
  ]) {
    assert.equal(measure(target,is_vertical,entry),expected);
    assert.equal(measure(target,is_vertical,entry),original(target,is_vertical?'vertical':'horizontal',entry));
  }
  const missing=runInNewContext(model+';measureContentBox',{});
  assert.equal(missing(target,false),null);
  target.padding.paddingLeft='auto';assert.equal(measure(target,false),null);

  const live=environment();const old=live.element();live.ids.set('basis',old);
  const inline=await start(live,'basis',false),block=await start(live,'basis',true);
  assert.deepEqual(inline.messages,[150]);assert.deepEqual(block.messages,[100]);
  assert.equal(live.observers.length,1);const native=live.observers[0];
  native.deliver(old,40,250);assert.deepEqual(inline.messages,[150,40]);assert.deepEqual(block.messages,[100,250]);
  live.mutate();assert.deepEqual(inline.messages,[150,40]);assert.deepEqual(block.messages,[100,250]);
  const state=live.document[Symbol.for('astryx.dioxus.sharedResizeObserver')];
  const staleCallbacks=[...state.callbacks.get(old).keys()];
  const subscribe=runInNewContext(shared+';observeResize',live.context);let peerCalls=0;
  const stopPeer=subscribe(old,()=>{peerCalls++;});
  await inline.stop();native.deliver(old,41,251);
  assert.deepEqual(inline.messages,[150,40]);assert.equal(block.messages.at(-1),251);assert.equal(peerCalls,2);
  const next=live.element(300,200,{paddingLeft:'0px',paddingRight:'0px',paddingTop:'0px',paddingBottom:'0px'});
  live.ids.set('basis',next);live.mutate();assert.equal(block.messages.at(-1),200);
  for(const callback of staleCallbacks)callback({target:old,contentBoxSize:[{inlineSize:999,blockSize:999}]});
  assert.equal(block.messages.at(-1),200);assert.deepEqual(inline.messages,[150,40]);
  native.deliver(next,300,0);assert.equal(block.messages.at(-1),null);
  native.deliver(next,300,Number.POSITIVE_INFINITY);assert.equal(block.messages.at(-1),null);
  native.deliver(next,300,201);assert.equal(block.messages.at(-1),201);
  live.ids.delete('basis');live.mutate();assert.equal(block.messages.at(-1),null);
  await block.stop();assert.deepEqual([...native.elements],[old]);
  stopPeer();assert.equal(native.elements.size,0);assert.equal(native.disconnects,1);
  assert.equal(live.document[Symbol.for('astryx.dioxus.sharedResizeObserver')],undefined);
  assert.ok(live.mutations.every(item=>!item.is_active));

  const absent=environment(false);absent.ids.set('basis',absent.element());
  const once=await start(absent,'basis',false);assert.deepEqual(once.messages,[150]);await once.stop();
  assert.equal(absent.document[Symbol.for('astryx.dioxus.sharedResizeObserver')],undefined);
  const late=environment();const pending=await start(late,'late',false);assert.deepEqual(pending.messages,[null]);
  late.ids.set('late',late.element());late.mutate();assert.equal(pending.messages.at(-1),150);await pending.stop();

  const viewport=environment();const horizontal=await start(viewport,null,false),vertical=await start(viewport,null,true);
  assert.deepEqual(horizontal.messages,[1200]);assert.deepEqual(vertical.messages,[1200]);
  viewport.window.innerWidth=1000;viewport.window.innerHeight=700;
  for(const callback of viewport.listeners.get('resize'))callback();
  assert.deepEqual(horizontal.messages,[1200,1000]);assert.deepEqual(vertical.messages,[1200,1000]);
  viewport.window.innerHeight=800;for(const callback of viewport.listeners.get('resize'))callback();
  assert.deepEqual(vertical.messages,[1200,1000]);
  await horizontal.stop();await vertical.stop();assert.equal(viewport.listeners.get('resize').size,0);
  assert.equal(viewport.observers.length,0);assert.equal(viewport.mutations.length,0);
  console.log('Resizable basis production-JS boundaries: source measurements, pooling, stale delivery, retargeting, optional native observer and cleanup passed.');
}
