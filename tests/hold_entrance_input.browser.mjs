// Offline Chrome entrance contracts. Source: pinned 476a315 Layer/holdEntranceInput.test.ts.
// Controlled finished promises test exact settlement; real WAAPI tests engine discovery.
import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';
import {fixtureSource} from './input_hold.browser.mjs';

function contracts(source) {
  const api = new Function(source)();
  const check = (value, label) => { if (!value) throw new Error(label); };
  const flush = async () => { for (let i=0; i<12; i++) await Promise.resolve(); };
  const deferred = () => { let resolve, reject; const promise = new Promise((r,j) => {resolve=r; reject=j;}); return {promise,resolve,reject}; };
  const animation = (finished, endTime = 300, playState = 'running') => ({finished, playState, effect:{getComputedTiming:() => ({endTime})}});
  const mount = animations => {
    const layer = document.createElement('div'); layer.append(document.createElement('button')); document.body.append(layer);
    if (animations) layer.getAnimations = () => animations;
    return layer;
  };
  const releases = [], timers = new Map();
  const realSet = window.setTimeout, realClear = window.clearTimeout;
  let clock=0, next=0;
  window.setTimeout = (fn, ms=0) => {const id=++next; timers.set(id,{fn, at:clock+ms}); return id;};
  window.clearTimeout = id => timers.delete(id);
  const advance = async ms => { clock+=ms; for (const [id,timer] of [...timers]) if (timer.at<=clock) {timers.delete(id);timer.fn();} await flush(); };
  const hold = (layer, options) => { const release=api.holdEntranceInput(layer, options); if (release) releases.push(release); return release; };
  return (async () => {
    try {
      const never = new Promise(() => {});
      for (const animations of [[], [animation(Promise.resolve(),300,'finished')], [animation(never,Infinity)], [animation(never,300,'paused')], [{playState:'running', effect:null}]]) {
        const layer=mount(animations);
        check(hold(layer) === null && !api.isInHeldLayer(layer), 'no finite running entrance returns null');
      }
      const missing=mount([animation(never)]);
      check(hold(missing,{entrance:null}) === null, 'missing designated entrance');
      const short=deferred(), long=deferred();
      const layer=mount([animation(short.promise,200),animation(long.promise,400),animation(never,Infinity)]);
      check(typeof hold(layer) === 'function', 'coarse finite entrance returns release');
      short.resolve(); await flush();
      check(api.isInHeldLayer(layer), 'all finite animations must complete');
      long.resolve(); await flush();
      check(!api.isInHeldLayer(layer), 'all finite completed, infinite ignored');
      const canceled=deferred(), canceledLayer=mount([animation(canceled.promise)]);
      hold(canceledLayer); canceled.reject(new DOMException('canceled','AbortError')); await flush();
      check(!api.isInHeldLayer(canceledLayer), 'rejection releases safely');
      const interrupted=deferred(), stillRunning=deferred();
      const interruptedLayer=mount([animation(interrupted.promise),animation(stillRunning.promise)]);
      hold(interruptedLayer); interrupted.reject(new Error('interrupted')); await flush();
      check(!api.isInHeldLayer(interruptedLayer), 'a rejected animation safely ends the entrance');
      stillRunning.resolve(); await flush();
      const old=deferred(), reopenedLayer=mount([animation(old.promise)]);
      const release=hold(reopenedLayer,{capMs:550}); release(); release();
      check(timers.size===0, 'manual release clears cap timer');
      const current=deferred(); reopenedLayer.getAnimations=() => [animation(current.promise)];
      hold(reopenedLayer); old.reject(new Error('stale')); await flush();
      check(api.isInHeldLayer(reopenedLayer), 'stale rejection does not release reopened entrance');
      current.resolve(); await flush();
      check(!api.isInHeldLayer(reopenedLayer), 'new entrance completes independently');
      const capped=mount([animation(never)]); hold(capped,{capMs:550});
      await advance(549); check(api.isInHeldLayer(capped), 'cap not early at 549ms');
      await advance(1); check(!api.isInHeldLayer(capped), 'cap releases exactly at 550ms');
      const panelEnd=deferred(), root=mount([]), panel=mount([animation(panelEnd.promise)]);
      hold(root,{entrance:panel,isModal:false});
      check(api.isInHeldLayer(root) && !api.isInHeldLayer(panel), 'designated entrance holds only root');
      check(root.lastElementChild.style.position==='absolute' && !root.lastElementChild.hasAttribute('popover'), 'nonmodal surface scope');
      panelEnd.resolve(); await flush(); check(!api.isInHeldLayer(root), 'panel settlement releases root');
      const earlyEnd=deferred(), early=mount([animation(earlyEnd.promise)]);
      hold(early,{capMs:550}); earlyEnd.resolve(); await flush();
      check(timers.size===0, 'animation completion clears unused cap');
      for (const capMs of [-1,Infinity,NaN,'550']) {
        let threw=false; try {hold(missing,{capMs});} catch(error) {threw=error instanceof TypeError;}
        check(threw && !api.isInHeldLayer(missing), 'invalid external cap rejected before holding');
      }
      // Engine-owned finite running animations, no stubbed getAnimations.
      const real=mount();
      const first=real.animate([{opacity:0},{opacity:1}],{duration:10000});
      const second=real.animate([{transform:'translateY(1px)'},{transform:'none'}],{duration:10000});
      check(hold(real)!==null, 'real WAAPI entrance discovered');
      first.finish(); await flush(); check(api.isInHeldLayer(real), 'real second animation still held');
      second.finish(); await flush(); check(!api.isInHeldLayer(real), 'real WAAPI finish settles');
      check(timers.size===0, 'entrance has no leftover timers');
      return true;
    } finally {
      releases.forEach(release=>release());
      window.setTimeout=realSet; window.clearTimeout=realClear;
    }
  })();
}

const source = await fixtureSource();
await withTarget(async ({send,evaluate,exceptions}) => {
  await send('Emulation.setEmulatedMedia',{features:[{name:'pointer',value:'coarse'}]});
  // Chrome pointer media is device-driven: touch emulation is the fixture's coarse primary.
  await send('Emulation.setTouchEmulationEnabled',{enabled:true,maxTouchPoints:5});
  await send('Page.navigate',{url:'about:blank'});
  assert.equal(await evaluate('matchMedia("(pointer: coarse)").matches'),true,'coarse fixture prerequisite');
  assert.equal(await evaluate(`(${contracts})(${JSON.stringify(source)})`),true);
  await send('Emulation.setTouchEmulationEnabled',{enabled:false});
  await send('Emulation.setEmulatedMedia',{features:[{name:'pointer',value:'fine'}]});
  assert.equal(await evaluate('matchMedia("(pointer: coarse)").matches'),false,'fine fixture prerequisite');
  assert.equal(await evaluate(`(() => {
    const api=new Function(${JSON.stringify(source)})();
    const layer=document.createElement('div'); document.body.append(layer);
    const animation=layer.animate([{opacity:0},{opacity:1}],{duration:10000});
    let count=0; const add=window.addEventListener;
    window.addEventListener=function(...args){count++;return add.apply(this,args);};
    try {return api.holdEntranceInput(layer)===null && !api.isInHeldLayer(layer) && count===0;}
    finally {window.addEventListener=add;animation.cancel();}
  })()`),true,'fine primary produces null with no listeners');
  assert.deepEqual(exceptions,[]);
});
console.log('hold_entrance_input: Chrome animation/lifetime contracts passed');
