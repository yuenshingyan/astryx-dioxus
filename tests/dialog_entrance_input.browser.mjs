// Mounted Dioxus integration, not an upstream-renderer or hardware comparison.
// Pause actual finite 200ms CSS animations after the production hold sees them;
// do not change their timing, keyframes, comparator tolerances or suite budget.
import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send,evaluate,waitFor,exceptions}) => {
  const info = "document.querySelector('#imperative-dialog-examples dialog:modal')";
  const mounted = "document.querySelector('#imperative-dialog-mount dialog:modal')";
  const shield = surface => `${surface}?.querySelector(':scope > [popover="manual"][aria-hidden="true"]')`;
  const byId = id => `document.getElementById(${JSON.stringify(id)})`;
  const frames = () => evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
  const key = async (key,code) => {
    for (const type of ['keyDown','keyUp']) await send('Input.dispatchKeyEvent',{
      type,key,code:key,windowsVirtualKeyCode:code,
      ...(type === 'keyDown' && key === 'Enter' ? {text:'\r'} : {}),
    });
  };
  const touch = (type,point) => send('Input.dispatchTouchEvent',{
    type,touchPoints:point ? [{...point,id:1,radiusX:1,radiusY:1,force:1}] : [],
  });
  const point = async (id,scroll = false) => evaluate(`(() => {
    const node = ${byId(id)};
    ${scroll ? "node.scrollIntoView({block:'center'});" : ''}
    const rect = node.getBoundingClientRect();
    return {x:rect.x+rect.width/2,y:rect.y+rect.height/2};
  })()`);
  const tap = async id => {
    const target = await point(id,true);
    // Outside a hold the requested action must actually own its fresh hit point.
    assert.equal(await evaluate(`document.elementFromPoint(${target.x},${target.y})?.closest('button')?.id`),id);
    await touch('touchStart',target); await touch('touchEnd');
  };
  const enter = async id => {
    await evaluate(`${byId(id)}.focus()`);
    assert.equal(await evaluate('document.activeElement.id'),id);
    await key('Enter',13);
  };
  const paused = async surface => {
    await waitFor(`${surface} && ${shield(surface)}`);
    assert.deepEqual(await evaluate('bridgeAnimations.map(animation => animation.effect.getTiming().duration)'),[200]);
    assert.equal(await evaluate('bridgeAnimations.every(animation => animation.playState === "paused")'),true);
  };
  const finish = async surface => {
    await evaluate('bridgeAnimations.forEach(animation => animation.finish())');
    await waitFor(`!${shield(surface)}`);
  };
  await send('Network.enable');
  await send('Network.setBlockedURLs',{urls:['https://*']});
  await send('Emulation.setDeviceMetricsOverride',{width:1280,height:800,deviceScaleFactor:1,mobile:false});
  await send('Emulation.setTouchEmulationEnabled',{enabled:true,maxTouchPoints:5});
  await send('Emulation.setEmulatedMedia',{features:[{name:'prefers-reduced-motion',value:'reduce'}]});
  await send('Page.navigate',{url:process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8267'});
  await send('Page.bringToFront');
  await waitFor(`${byId('imperative-dialog-mounted-open')} && matchMedia('(pointer:coarse)').matches`);
  await frames();
  await evaluate(`(() => {
    window.bridgeOriginalAnimations = Element.prototype.getAnimations;
    window.bridgeAnimations = [];
    window.bridgeClicks = [];
    window.bridgeTestLifetime = new AbortController();
    document.addEventListener('click',event => {
      if (event.isTrusted && event.detail > 0) bridgeClicks.push(event.target.closest('button')?.id ?? event.target.nodeName);
    },{capture:true,signal:bridgeTestLifetime.signal});
    Element.prototype.getAnimations = function(...args) {
      const animations = bridgeOriginalAnimations.apply(this,args);
      if (this.matches('dialog:modal') && this.closest('#imperative-dialog-examples, #imperative-dialog-mount')) {
        const pending = animations.filter(animation => animation.playState === 'running');
        bridgeAnimations = pending;
        queueMicrotask(() => pending.forEach(animation => {
          if (animation.playState === 'running') animation.pause();
        }));
      }
      return animations;
    };
  })()`);
  try {
    await tap('imperative-dialog-info');
    await paused(info);
    assert.equal(await evaluate(`${info}.dataset.dialogEntering`),'touch');
    const hiddenAction = await point('imperative-dialog-hide');
    assert.equal(await evaluate(`document.elementFromPoint(${hiddenAction.x},${hiddenAction.y}) === ${shield(info)}`),true);
    await touch('touchStart',hiddenAction); await touch('touchEnd');
    await frames();
    assert.equal(await evaluate(`Boolean(${info})`),true,'actual entrance touch must not activate Hide');
    await enter('imperative-dialog-replace');
    await waitFor(`${info}?.textContent.includes('Replacement content')`);
    assert.equal(await evaluate(`Boolean(${shield(info)})`),true,'keyboard activation passes without releasing pointer hold');
    await finish(info);
    await tap('imperative-dialog-hide');
    await waitFor(`!${info}`);
    console.log('dialog_entrance_input: held native tap, live keyboard replacement and next free touch passed');

    // Keyboard focus changes do not erase actual touch history. Escape closes
    // the paused entrance; its eventual animation rejection cannot end a reopen.
    await enter('imperative-dialog-info'); await paused(info);
    assert.equal(await evaluate(`${info}.dataset.dialogEntering`),'touch');
    await key('Escape',27); await waitFor(`!${info}`);
    await enter('imperative-dialog-info'); await paused(info);
    await frames();
    assert.equal(await evaluate(`Boolean(${shield(info)})`),true,'old close completion must not release a new entrance');
    await key('Escape',27); await waitFor(`!${info}`);
    console.log('dialog_entrance_input: keyboard history, close and fresh paused reopen passed');

    await tap('imperative-dialog-mounted-open'); await paused(mounted);
    await evaluate(`window.bridgeOldDialog = ${mounted}; bridgeClicks.length = 0`);
    const heldPoint = await point('imperative-dialog-mounted-hide');
    assert.equal(await evaluate(`document.elementFromPoint(${heldPoint.x},${heldPoint.y}) === ${shield(mounted)}`),true);
    await touch('touchStart',heldPoint);
    await enter('imperative-dialog-mounted-unmount');
    await waitFor(`${byId('imperative-dialog-mount')}.dataset.mounted === 'false' && !${mounted}`);
    await touch('touchEnd'); await frames();
    assert.deepEqual(await evaluate('bridgeClicks'),[],'held pointer must not leak a compatibility click after owner removal');
    assert.equal(await evaluate(`(() => {
      const state = globalThis[Symbol.for('astryx.dioxus.shared/layer/input-hold-entrance/v1')];
      return !state.held.has(bridgeOldDialog) && !state.heldDocuments.has(document);
    })()`),true,'unmount removes retained Layer hold ownership, not just its DOM');
    await tap('imperative-dialog-mount-toggle');
    await waitFor(byId('imperative-dialog-mounted-open'));
    assert.deepEqual(await evaluate('bridgeClicks'),['imperative-dialog-mount-toggle']);
    await tap('imperative-dialog-mounted-open'); await paused(mounted);
    await frames();
    assert.equal(await evaluate(`Boolean(${shield(mounted)})`),true,'old owner completion must not release the new owner');
    await enter('imperative-dialog-mounted-unmount');
    await waitFor(`${byId('imperative-dialog-mount')}.dataset.mounted === 'false'`);
    assert.deepEqual(exceptions,[]);
    console.log('dialog_entrance_input: native held press across owner unmount, no ghost click and immediate remount passed');
  } finally {
    await evaluate(`Element.prototype.getAnimations = bridgeOriginalAnimations; bridgeTestLifetime.abort()`);
  }
});
