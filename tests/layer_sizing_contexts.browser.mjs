import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send,evaluate,waitFor,exceptions}) => {
  const id = name => `document.getElementById(${JSON.stringify('nullable-sizing-'+name)})`;
  const read = name => evaluate(`(() => {const d=${id(name)}.dataset;return [d.inheritedSize,d.inheritedIcon,d.consumerSize,d.consumerIcon,d.resolvedSize,d.resolvedIcon];})()`);
  const frames = () => evaluate('new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)))');
  await send('Network.enable');
  await send('Network.setBlockedURLs',{urls:['https://*']});
  await send('Page.navigate',{url:process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8080'});
  await send('Page.bringToFront');
  await waitFor(`${id('boundary')} && document.hasFocus()`);
  await evaluate('document.fonts.ready');
  assert.deepEqual(await evaluate(`[${id('outside')}.dataset.sizeProvider,${id('outside')}.dataset.iconProvider]`),['false','false']);
  const cleared = ['none','none','lg','sm','md','md'];
  for (const name of ['outside','boundary','nested']) assert.deepEqual(await read(name),cleared,name);
  for (const name of ['boundary','nested']) {
    assert.deepEqual(await evaluate(`[${id(name)}.dataset.sizeProvider,${id(name)}.dataset.iconProvider]`),['true','true']);
    assert.equal(await evaluate(`${id(name)}.querySelector('button').dataset.size`),'md');
    assert.equal(await evaluate(`getComputedStyle(${id(name)}.querySelector('.astryx-icon')).width`),'20px');
  }
  assert.deepEqual(await read('inherited'),['sm','lg','sm','lg','sm','lg']);
  assert.deepEqual(await read('inner-probe'),['lg','sm','lg','sm','lg','sm']);
  assert.deepEqual(await read('direct'),['md','md','md','md','md','md'],'explicit Medium remains a concrete default');
  await evaluate(`${id('input')}.focus(); window.sizingInput=${id('input')}; window.sizingProbe=${id('boundary')}; window.sizingButton=sizingProbe.querySelector('button'); window.sizingIcon=sizingProbe.querySelector('.astryx-icon');`);
  await send('Input.insertText',{text:'Retained sizing draft'});
  for (const [control,probe,expected] of [
    ['outer','inherited',['lg','sm','lg','sm','lg','sm']],
    ['inner','inner-probe',['sm','lg','sm','lg','sm','lg']],
    ['clear-size','direct',['none','md','lg','md','md','md']],
    ['clear-icon','direct',cleared],
    ['restore','direct',['lg','xsm','lg','xsm','lg','xsm']],
  ]) {
    // Programmatic parent updates isolate retention from native button focus transfer.
    await evaluate(`${id(control)}.click()`);
    await waitFor(`${id(probe)}.dataset.inheritedSize===${JSON.stringify(expected[0])} && ${id(probe)}.dataset.inheritedIcon===${JSON.stringify(expected[1])}`);
    await frames();
    assert.deepEqual(await read(probe),expected);
    assert.equal(await evaluate(`${id(probe)}.querySelector('button').dataset.size`),expected[4]);
    assert.equal(await evaluate(`getComputedStyle(${id(probe)}.querySelector('.astryx-icon')).width`),
      {xsm:'12px',sm:'16px',md:'20px',lg:'24px'}[expected[5]],'actual icon follows every concrete/cleared transition');
    for (const name of ['boundary','nested']) assert.deepEqual(await read(name),cleared);
    assert.deepEqual(await evaluate(`[${id('input')}===sizingInput,${id('boundary')}===sizingProbe,sizingProbe.querySelector('button')===sizingButton,sizingProbe.querySelector('.astryx-icon')===sizingIcon,document.activeElement===sizingInput,sizingInput.value]`),
      [true,true,true,true,true,'Retained sizing draft']);
    assert.equal(await evaluate(`getComputedStyle(sizingIcon).width`),'20px');
  }
  assert.deepEqual(await read('sibling'),await read('inherited'));
  assert.equal(await evaluate(`${id('direct')}.querySelector('button').dataset.size`),'lg');
  assert.equal(await evaluate(`getComputedStyle(${id('direct')}.querySelector('.astryx-icon')).width`),'12px');
  assert.deepEqual(exceptions,[]);
  console.log('Nullable sizing: raw absence, concrete Medium, consumer fallbacks, live inner/direct providers and retained input/focus/DOM passed');
});
