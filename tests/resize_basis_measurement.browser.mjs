import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {withTarget} from './card_metrics.mjs';
import {verifyMeasurementContract} from './fixtures/resizable-basis/measurement-contract.mjs';
import {referenceMeasureContentBox} from './fixtures/resizable-basis/reference.mjs';

const url=process.env.RESIZE_BASIS_URL;
assert.ok(url);
const model=readFileSync(new URL('../src/resizable/resizable_model.js',import.meta.url),'utf8');
const shared=readFileSync(new URL('../src/utils/shared_resize_observer.js',import.meta.url),'utf8');
await verifyMeasurementContract();
await withTarget(async({send,evaluate,waitFor,exceptions})=>{
  await send('Page.addScriptToEvaluateOnNewDocument',{source:`(() => {
    const Native=window.ResizeObserver;const records=[];const resizeListeners=new Set();
    window.__basisResources={records,resizeListeners};
    window.ResizeObserver=class extends Native {
      constructor(callback){super((entries,observer)=>callback(entries,observer));this.record={targets:new Set()};records.push(this.record);}
      observe(target,options){super.observe(target,options);this.record.targets.add(target);}
      unobserve(target){super.unobserve(target);this.record.targets.delete(target);}
      disconnect(){super.disconnect();this.record.targets.clear();}
    };
    const add=window.addEventListener,remove=window.removeEventListener;
    window.addEventListener=function(type,callback,...rest){if(type==='resize')resizeListeners.add(callback);return add.call(this,type,callback,...rest);};
    window.removeEventListener=function(type,callback,...rest){if(type==='resize')resizeListeners.delete(callback);return remove.call(this,type,callback,...rest);};
  })()`});
  await send('Page.navigate',{url});
  await waitFor('document.getElementById("measurement-owners") !== null');
  const values=()=>evaluate(`Object.fromEntries([...document.querySelectorAll('output')].map(node=>[node.id,Number(node.textContent)]))`);
  const expected={'content-inline':80,'content-block':40,'border-inline':87,'border-block':47,'logical-inline':20,'logical-block':125,'viewport-inline':120,'viewport-block':120,'one-time':80};
  for(const [id,value] of Object.entries(expected))await waitFor(`Number(document.getElementById(${JSON.stringify(id)}).textContent) === ${value}`);
  const initial=await values();for(const [id,value] of Object.entries(expected))assert.equal(initial[id],value,id);
  await waitFor(`document.querySelector('[role="separator"][aria-label="Resize logical block"]').getAttribute('aria-valuenow') === '125'`);
  assert.equal(await evaluate(`document.getElementById('logical-block-pane').getBoundingClientRect().width`),125);
  await evaluate(`document.querySelector('[role="separator"][aria-label="Resize logical block"]').focus();true`);
  await send('Input.dispatchKeyEvent',{type:'keyDown',key:'ArrowDown',code:'ArrowDown',windowsVirtualKeyCode:40});
  await send('Input.dispatchKeyEvent',{type:'keyUp',key:'ArrowDown',code:'ArrowDown',windowsVirtualKeyCode:40});
  await waitFor(`document.querySelector('[role="separator"][aria-label="Resize logical block"]').getAttribute('aria-valuenow') === '135' && document.getElementById('logical-block-pane').getBoundingClientRect().width === 135`);

  // Both functions receive the same real native observer entry, not synthetic
  // dimensions or candidate-derived expected values.
  await evaluate(`(() => {
    const candidate=(()=>{${model};return measureContentBox;})();
    const reference=(${referenceMeasureContentBox.toString()});
    const fractional=document.createElement('div');fractional.id='basis-fractional';fractional.style.cssText='width:81.5px;height:33.25px;padding:7px;border:2px solid;box-sizing:content-box';document.body.append(fractional);
    const results={};const observer=new ResizeObserver(entries=>{
      for(const entry of entries){const node=entry.target;results[node.id]={inline:candidate(node,false,entry),block:candidate(node,true,entry),referenceInline:reference(node,'horizontal',entry),referenceBlock:reference(node,'vertical',entry),fallbackInline:candidate(node,false),fallbackBlock:candidate(node,true),referenceFallbackInline:reference(node,'horizontal'),referenceFallbackBlock:reference(node,'vertical')};}
    });
    for(const id of ['basis-content','basis-border','basis-logical','basis-fractional'])observer.observe(document.getElementById(id));
    window.__basisOracle={observer,results};return true;
  })()`);
  await waitFor('Object.keys(window.__basisOracle.results).length === 4');
  const oracle=await evaluate('window.__basisOracle.results');
  for(const entry of Object.values(oracle)) {
    assert.equal(entry.inline,entry.referenceInline);assert.equal(entry.block,entry.referenceBlock);
    assert.equal(entry.fallbackInline,entry.referenceFallbackInline);assert.equal(entry.fallbackBlock,entry.referenceFallbackBlock);
  }
  assert.equal(oracle['basis-content'].inline,160);assert.equal(oracle['basis-content'].block,80);
  assert.equal(oracle['basis-border'].inline,174);assert.equal(oracle['basis-border'].block,94);
  assert.equal(oracle['basis-logical'].inline,40);assert.equal(oracle['basis-logical'].block,250);
  assert.equal(oracle['basis-logical'].fallbackInline,250);assert.equal(oracle['basis-logical'].fallbackBlock,40);
  assert.equal(oracle['basis-fractional'].inline,81.5);assert.equal(oracle['basis-fractional'].block,33.25);
  await evaluate('window.__basisOracle.observer.disconnect();true');

  await evaluate(`document.getElementById('basis-content').style.width='200px';true`);
  await waitFor(`Number(document.getElementById('content-inline').textContent) === 100`);
  assert.equal((await values())['one-time'],80);
  await evaluate(`document.getElementById('select-size').click();true`);
  await waitFor(`Number(document.getElementById('one-time').textContent) === 93`);
  await evaluate(`document.getElementById('basis-content').style.width='180px';true`);
  await waitFor(`Number(document.getElementById('content-inline').textContent) === 90`);
  assert.equal((await values())['one-time'],93);

  await evaluate(`(() => {const node=document.createElement('div');node.id='external-basis';node.style.cssText='width:160px;height:80px;padding:10px 20px;border:3px solid;box-sizing:content-box';document.body.append(node);return true;})()`);
  await waitFor(`Number(document.getElementById('external').textContent) === 80`);
  // Keep an independently owned subscriber alive through hook retarget/unmount.
  await evaluate(`(() => {const subscribe=(()=>{${shared};return observeResize;})();window.__basisPeerInline=null;window.__basisPeer=subscribe(document.getElementById('external-basis'),entry=>{window.__basisPeerInline=entry?.contentBoxSize?.[0]?.inlineSize??null;});return true;})()`);
  await evaluate(`(() => {const old=document.getElementById('external-basis');old.id='retired-basis';const next=document.createElement('div');next.id='external-basis';next.style.cssText='width:240px;height:60px;padding:12px;border:2px solid;box-sizing:content-box';document.body.append(next);return true;})()`);
  await waitFor(`Number(document.getElementById('external').textContent) === 120`);
  await evaluate(`document.getElementById('retired-basis').style.width='900px';true`);
  await waitFor('window.__basisPeerInline === 900');
  await evaluate('new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)))');
  assert.equal((await values()).external,120);
  await send('Emulation.setDeviceMetricsOverride',{width:1000,height:900,deviceScaleFactor:1,mobile:false});
  await waitFor(`Number(document.getElementById('viewport-inline').textContent) === 100 && Number(document.getElementById('viewport-block').textContent) === 100`);
  await send('Emulation.setDeviceMetricsOverride',{width:1000,height:1100,deviceScaleFactor:1,mobile:false});
  await waitFor('window.innerHeight === 1100');assert.equal((await values())['viewport-block'],100);
  const ownedResize=await evaluate(`[...window.__basisResources.resizeListeners].filter(callback=>callback.name==='measureViewport').length`);
  assert.equal(ownedResize,2);
  await evaluate(`document.getElementById('toggle-owner').click();true`);
  await waitFor(`!document.getElementById('measurement-owners') && [...window.__basisResources.resizeListeners].filter(callback=>callback.name==='measureViewport').length === 0`);
  await waitFor(`window.__basisResources.records.reduce((count,record)=>count+record.targets.size,0) === 1`);
  assert.equal(await evaluate(`[...document[Symbol.for('astryx.dioxus.sharedResizeObserver')].callbacks.keys()][0].id`),'retired-basis');
  await evaluate('window.__basisPeer();true');
  await waitFor(`document[Symbol.for('astryx.dioxus.sharedResizeObserver')] === undefined && window.__basisResources.records.every(record=>record.targets.size === 0)`);
  await evaluate(`document.getElementById('toggle-owner').click();true`);
  await waitFor(`Number(document.getElementById('logical-block').textContent) === 125 && Number(document.getElementById('viewport-block').textContent) === 100`);
  await evaluate(`document.getElementById('toggle-owner').click();true`);
  await waitFor(`!document.getElementById('measurement-owners') && document[Symbol.for('astryx.dioxus.sharedResizeObserver')] === undefined`);
  assert.deepEqual(exceptions,[]);
  console.log('Resizable basis: native source comparison, padding/borders, logical axes, 125→135px keyboard/pane values, width-based viewport, one-time selection, ID retarget, peer isolation and unmount/remount cleanup passed.');
});
