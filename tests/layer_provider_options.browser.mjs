import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send,evaluate,waitFor,exceptions}) => {
  const byId = id => `document.getElementById(${JSON.stringify(id)})`;
  const section = id => byId(id);
  const viewport = id => `${section(id)}.querySelector('.astryx-toast-viewport')`;
  const rows = id => `${viewport(id)}.querySelectorAll('[data-toast-id]')`;
  const frames = () => evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
  const click = async id => {
    await evaluate(`${byId(id)}.scrollIntoView({block:'center'})`);
    await frames();
    const at = await evaluate(`(() => {const r=${byId(id)}.getBoundingClientRect();return {x:r.x+r.width/2,y:r.y+r.height/2};})()`);
    assert.equal(await evaluate(`document.elementFromPoint(${at.x},${at.y})?.closest('button')?.id`),id);
    for (const type of ['mouseMoved','mousePressed','mouseReleased']) {
      await send('Input.dispatchMouseEvent',{type,...at,button:type==='mouseMoved'?'none':'left',
        buttons:type==='mousePressed'?1:0,clickCount:1});
    }
  };
  await send('Network.enable');
  await send('Network.setBlockedURLs',{urls:['https://*']});
  await send('Emulation.setDeviceMetricsOverride',{width:1280,height:800,deviceScaleFactor:1,mobile:false});
  await send('Emulation.setEmulatedMedia',{features:[{name:'prefers-reduced-motion',value:'reduce'}]});
  await send('Page.navigate',{url:process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8279'});
  await send('Page.bringToFront');
  await waitFor(`${byId('layer-provider-show-five')} && document.hasFocus()`);
  await evaluate('document.fonts.ready');
  // Isolate the supplementary toast/bar recipe from the original 56px bar.
  await evaluate("document.querySelector('#layer-provider-examples button').click()");
  await waitFor(`!${byId('layer-provider-bottom-bar')}`);

  const topId = 'layer-provider-toast-placement';
  const barId = 'layer-provider-toast-bottom-bar';
  const top = viewport(topId), bottom = viewport(barId);
  assert.equal(await evaluate(`${top} === null && ${bottom} === null`),true);
  await click('layer-provider-show-five');
  await waitFor(`${top}?.matches(':popover-open')`);
  assert.equal(await evaluate(`${top}.dataset.position`),'top-end');
  assert.equal(await evaluate(`${rows(topId)}.length`),3);
  assert.deepEqual(await evaluate(`[...${rows(topId)}].map(node=>node.querySelector('.astryx-hosted-toast__body').textContent)`),
    ['Notification 3','Notification 4','Notification 5']);
  await waitFor(`(() => {
    const r=${top}.querySelector('.astryx-hosted-toast').getBoundingClientRect();
    return r.height>0 && r.right>innerWidth/2 && r.top<innerHeight/2;
  })()`);

  await click('layer-provider-toast-bar-toggle');
  const bar = byId('layer-provider-toast-floating-bar');
  await waitFor(bar);
  assert.equal(await evaluate(`${bar}.getBoundingClientRect().height`),56);
  assert.equal(await evaluate(`${bar}.getBoundingClientRect().bottom`),800);
  await click('layer-provider-show-above-bar');
  await waitFor(`${bottom}?.matches(':popover-open')`);
  assert.equal(await evaluate(`${bottom}.dataset.position`),'bottom-end');
  assert.equal(await evaluate(`getComputedStyle(${bottom}).bottom`),'56px');
  await waitFor(`(() => {
    const r=${bottom}.querySelector('.astryx-hosted-toast').getBoundingClientRect();
    return r.height>0 && r.bottom<=${bar}.getBoundingClientRect().top;
  })()`);
  await click('layer-provider-toast-bar-toggle');
  await waitFor(`${bar} === null && getComputedStyle(${bottom}).bottom === '0px'`);

  const reactiveId = 'layer-provider-toast-reactive';
  const reactive = viewport(reactiveId);
  const input = byId('layer-provider-retained-input');
  const layer = `${section(reactiveId)}.querySelector('[role="dialog"][aria-label="Configured provider layer"]')`;
  const edges = node => evaluate(`['block-start','block-end','inline-start','inline-end'].map(edge=>${node}.style.getPropertyValue('--_astryx-layer-inset-'+edge))`);
  const inherited = ['40px','56px','20px','2rem'];
  assert.equal(await evaluate(reactive),null);
  assert.deepEqual(await edges(layer),inherited);
  await click('layer-provider-show-seven');
  await waitFor(`${reactive}?.matches(':popover-open')`);
  assert.equal(await evaluate(`${rows(reactiveId)}.length`),3,'nested maxVisible=1 cannot configure the outer host');
  assert.equal(await evaluate(`${reactive}.dataset.position`),'top-end');
  await evaluate(`${input}.focus()`);
  await send('Input.insertText',{text:'Retained application draft'});
  await evaluate(`window.retainedProviderInput=${input};
    window.retainedProviderViewport=${reactive};
    window.retainedProviderNewest=${reactive}.querySelector('[data-toast-id]:last-child');`);

  for (const [preset,position,expectedEdges,visible] of [
    ['zero','top-start',['0px','0px','0px','0px'],7],
    ['shift','bottom-start',['13px','56px','20px','9px'],5],
    ['inherit','top-end',inherited,3],
    ['zero','top-start',['0px','0px','0px','0px'],7],
  ]) {
    // A parent settings update must not steal focus from the application input.
    await evaluate(`${byId(`layer-provider-preset-${preset}`)}.click()`);
    await waitFor(`${reactive}.dataset.position === ${JSON.stringify(position)} && ${rows(reactiveId)}.length === ${visible}`);
    await frames();
    assert.deepEqual(await edges(reactive),expectedEdges);
    if (preset === 'zero') {
      assert.deepEqual(await evaluate(`(() => {const style=getComputedStyle(${reactive});return [style.top,style.left,style.right];})()`),
        ['0px','0px','0px'],'zero clears the actual top and inline viewport geometry, not just serialized variables');
    }
    assert.deepEqual(await edges(layer),inherited,'toast-only settings cannot mutate anchored layer insets');
    assert.equal(await evaluate(`${section(reactiveId)}.querySelectorAll('.astryx-toast-viewport').length`),1);
    assert.deepEqual(await evaluate(`[
      ${input}===retainedProviderInput, ${reactive}===retainedProviderViewport,
      ${reactive}.querySelector('[data-toast-id]:last-child')===retainedProviderNewest,
      document.activeElement===${input}, ${input}.value,
    ]`),[true,true,true,true,'Retained application draft']);
    const bodies = await evaluate(`[...${rows(reactiveId)}].map(node=>node.querySelector('.astryx-hosted-toast__body').textContent)`);
    assert.deepEqual(bodies,Array.from({length:visible},(_,index)=>`Notification ${8-visible+index}`));
  }
  await evaluate(`${byId('layer-provider-preset-zero-bottom')}.click()`);
  await waitFor(`${reactive}.dataset.position === 'bottom-end'`);
  await frames();
  assert.deepEqual(await evaluate(`(() => {const style=getComputedStyle(${reactive});return [style.bottom,style.left,style.right];})()`),
    ['0px','0px','0px'],'zero also clears actual bottom geometry');
  assert.deepEqual(await edges(layer),inherited);
  await evaluate(`${byId('layer-provider-preset-zero')}.click()`);
  await waitFor(`${reactive}.dataset.position === 'top-start'`);
  await evaluate(`${section(reactiveId)}.dir='rtl'`);
  await frames();
  assert.equal(await evaluate(`getComputedStyle(${reactive}).direction`),'rtl');
  assert.deepEqual(await edges(reactive),['0px','0px','0px','0px']);
  assert.deepEqual(await edges(layer),inherited);
  await waitFor(`${reactive}.querySelector('.astryx-hosted-toast').getBoundingClientRect().right>innerWidth/2`);
  assert.deepEqual(exceptions,[]);
  console.log('LayerProvider options: saved top-end/3 and toast/bar recipes, all zero edges, reactive root precedence, retained queue/app/input/rows and RTL passed');
});
