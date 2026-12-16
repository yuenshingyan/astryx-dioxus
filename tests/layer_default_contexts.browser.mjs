import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send,evaluate,waitFor,exceptions}) => {
  const id = suffix => `document.getElementById(${JSON.stringify('default-context-'+suffix)})`;
  const item = suffix => `document.querySelector('[data-testid="default-context-${suffix}-item-label"]')`;
  const hasDivider = suffix => evaluate(`${id(suffix)}.getAttribute('data-divider')==='true'`);
  const frames = () => evaluate('new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)))');
  await send('Network.enable');
  await send('Network.setBlockedURLs',{urls:['https://*']});
  await send('Page.navigate',{url:process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8080'});
  await send('Page.bringToFront');
  await waitFor(`${id('boundary')} && document.hasFocus()`);
  await evaluate('document.fonts.ready');
  assert.equal(await hasDivider('outer-header'),true);
  assert.equal(await hasDivider('sibling-footer'),true);
  assert.equal(await evaluate(`document.querySelector('[data-testid="default-context-outer-item"]').tagName`),'DIV');
  const assertCleared = async () => {
    for (const suffix of ['clear-header','clear-footer','deep-header']) assert.equal(await hasDivider(suffix),false,suffix);
    for (const suffix of ['clear','deep']) assert.equal(await evaluate(`${item(suffix)}?.tagName`),'DT');
    assert.equal(await evaluate(`${item('clear')}.parentElement===${id('clear-list')} && ${item('clear')}.nextElementSibling.tagName==='DD'`),true);
  };
  await assertCleared();
  await evaluate(`${id('input')}.focus();window.defaultInput=${id('input')};window.defaultBoundary=${id('boundary')};window.defaultHeader=${id('clear-header')};`);
  await send('Input.insertText',{text:'Retained default context draft'});
  for (const [control,is_outer,is_inner,is_stacked] of [
    ['outer-off',false,true,true],
    ['outer-none',false,true,true],
    ['outer-on',true,true,true],
    ['inner-off',true,false,false],
    ['inner-none',true,false,false],
    ['inner-on',true,true,true],
  ]) {
    // Parent settings updates, not a claim that clicking another button keeps focus.
    await evaluate(`${id(control)}.click()`);
    await waitFor(`${id('outer-header')}.hasAttribute('data-divider')===${is_outer} && ${id('inner-header')}.hasAttribute('data-divider')===${is_inner} && !!document.querySelector('[data-testid="default-context-inner-item"]')===${is_stacked}`);
    await frames();
    assert.equal(await hasDivider('sibling-footer'),is_outer);
    for (const suffix of ['inner-header','inner-footer','grandchild-header']) assert.equal(await hasDivider(suffix),is_inner,suffix);
    assert.equal(await evaluate(`!!document.querySelector('[data-testid="default-context-inner-item"]')`),is_stacked);
    if (!is_stacked) assert.equal(await evaluate(`${item('inner')}.tagName`),'DT');
    await assertCleared();
    assert.deepEqual(await evaluate(`[${id('input')}===defaultInput,${id('boundary')}===defaultBoundary,${id('clear-header')}===defaultHeader,document.activeElement===defaultInput,defaultInput.value]`),
      [true,true,true,true,'Retained default context draft']);
  }
  assert.deepEqual(exceptions,[]);
  console.log('Layer divider/metadata defaults: public fallback/overrides, inner and omitted inheritance, nested isolation, native term/value shape and retained input/focus/DOM passed');
});
