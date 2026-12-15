import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Source-derived contract: Layer/layerTextReset.stylex.ts (16 properties),
// layerStructureReset.stylex.ts (two named channels), plus Dialog's existing
// primary color. Not independent upstream visual, device, or speech evidence.
const properties = [
  'fontFamily', 'fontSize', 'fontWeight', 'lineHeight', 'fontStyle',
  'textAlign', 'textAlignLast', 'textIndent', 'textTransform', 'letterSpacing',
  'wordSpacing', 'textShadow', 'whiteSpace', 'wordBreak', 'overflowWrap',
  'hyphens', 'color',
];

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  const byId = id => `document.getElementById(${JSON.stringify(id)})`;
  const root = byId('layer-reset-example');
  const modal = `${root}.querySelector('dialog:modal')`;
  const surface = `${root}.querySelector('dialog')`;
  const inline = byId('layer-reset-inline');
  const reference = byId('layer-reset-reference');
  const frames = () => evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
  const settled = async () => {
    await waitFor('document.visibilityState === "visible" && document.hasFocus()');
    await evaluate('document.fonts.ready.then(() => true)');
    await waitFor(`${root}.getAnimations({subtree:true}).every(a => a.playState !== 'running' && a.playState !== 'pending')`);
    await frames();
  };
  const hitPoint = async id => {
    await evaluate(`${byId(id)}.scrollIntoView({block:'center',inline:'center',behavior:'instant'})`);
    await settled();
    return evaluate(`(() => {
      const node = ${byId(id)}, r = node.getBoundingClientRect();
      const x = r.left + r.width / 2, y = r.top + r.height / 2;
      if (!r.width || !r.height || !node.contains(document.elementFromPoint(x,y)))
        throw new Error('Fresh hit test failed: ' + node.id);
      return {x,y};
    })()`);
  };
  const mouse = async id => {
    const {x,y} = await hitPoint(id);
    await send('Input.dispatchMouseEvent', {type:'mouseMoved',x,y});
    // Recheck after moving the pointer; never fall back to synthetic click().
    assert.equal(await evaluate(`${byId(id)}.contains(document.elementFromPoint(${x},${y}))`), true);
    for (const type of ['mousePressed','mouseReleased'])
      await send('Input.dispatchMouseEvent', {type,x,y,button:'left',clickCount:1});
    await frames();
    await settled();
  };
  const enter = async id => {
    await hitPoint(id);
    await evaluate(`${byId(id)}.focus()`);
    assert.equal(await evaluate('document.activeElement.id'), id);
    for (const type of ['keyDown','keyUp'])
      await send('Input.dispatchKeyEvent', {type,key:'Enter',code:'Enter',windowsVirtualKeyCode:13,
        ...(type === 'keyDown' ? {text:'\r'} : {})});
    await frames();
    await settled();
  };
  const typography = expression => evaluate(`(() => {
    const s = getComputedStyle(${expression});
    return Object.fromEntries(${JSON.stringify(properties)}.map(p => [p,s[p]]));
  })()`);
  const channels = expression => evaluate(`(() => {
    const s = getComputedStyle(${expression});
    return ['--step-connector-gap','--_astryx-text-overflow-wrap'].map(p => s.getPropertyValue(p).trim());
  })()`);
  const compare = (actual, expected, label) => {
    for (const property of properties)
      assert.equal(actual[property], expected[property], `${label}: ${property}`);
  };
  const preserved = async expression => {
    assert.deepEqual(await evaluate(`(() => {
      const s = getComputedStyle(${expression});
      return [s.direction,s.writingMode,s.getPropertyValue('--layer-reset-unrelated').trim(),
        s.getPropertyValue('--step-unrelated').trim()];
    })()`), ['rtl','vertical-rl','retained','29px']);
    for (const token of ['--font-family-body','--text-body-size','--text-body-weight','--text-body-leading','--color-text-primary']) {
      const values = await evaluate(`[${expression},${reference}].map(e => getComputedStyle(e).getPropertyValue(${JSON.stringify(token)}).trim())`);
      assert.equal(values[0], values[1], `active local token preserved: ${token}`);
      assert.notEqual(values[0], '');
    }
  };
  const probe = async (expression, prefix, expected, expectedChannels = ['', '']) => {
    compare(await typography(expression), expected, prefix);
    await preserved(expression);
    assert.deepEqual(await channels(expression), expectedChannels, `${prefix}: exact named channel values`);
    assert.equal(await evaluate(`getComputedStyle(${byId(prefix+'-text')}).overflowWrap`),
      expectedChannels[1] || 'break-word', `${prefix}: Text fallback`);
    const inner = byId(prefix+'-inner');
    assert.deepEqual(await channels(inner), ['31px','normal'], 'inner structural overrides survive');
    assert.equal(await evaluate(`getComputedStyle(${inner}).fontStyle`), 'oblique');
    assert.equal(await evaluate(`getComputedStyle(${inner}).textAlign`), 'end');
    assert.equal(await evaluate(`getComputedStyle(${inner}).letterSpacing`), '2px');
    assert.equal(await evaluate(`getComputedStyle(${byId(prefix+'-inner-text')}).overflowWrap`), 'normal');
  };
  const baseline = async () => {
    const expected = await typography(reference);
    await probe(modal, 'layer-reset-modal', expected);
    await probe(inline, 'layer-reset-inline', expected);
    compare(await typography(byId('layer-reset-modal-plain')), expected, 'plain modal descendant');
    compare(await typography(byId('layer-reset-inline-plain')), expected, 'plain inline descendant');
    return expected;
  };
  const open = async () => {
    await mouse('layer-reset-open');
    await waitFor(modal);
    await settled();
    assert.equal(await evaluate(`${root}.dataset.open`), 'true');
    assert.equal(await evaluate(`${modal}.getAttribute('aria-label')`), 'Layer reset modal');
  };
  const hide = async () => {
    await enter('layer-reset-hide');
    await waitFor(`!${modal} && ${root}.dataset.open === 'false'`);
    await settled();
  };

  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls:['https://*']});
  await send('Page.navigate', {url:process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8241'});
  await waitFor(root);
  await send('Page.bringToFront');
  await settled();
  assert.equal(await evaluate(`${root}.dataset.open`), 'false');
  assert.equal(await evaluate(modal), null, 'initial modal is closed');
  assert.equal(await evaluate(`${surface}.classList.contains('layer-reset-caller')`), false);
  assert.deepEqual(await evaluate(`(() => {
    const e = ${inline};
    return [e.tagName,e.hidden,e.hasAttribute('open'),e.hasAttribute('role'),
      e.hasAttribute('aria-modal'),!!e.querySelector('[autofocus]')];
  })()`), ['DIV',false,false,false,false,false], 'visible inline preview has no modal semantics or autofocus');
  assert.deepEqual(await channels(byId('layer-reset-hostile')), ['17px','anywhere']);
  assert.equal(properties.length, 17);
  const initial = await typography(reference);
  const hostile = await typography(byId('layer-reset-hostile'));
  for (const property of properties) assert.notEqual(hostile[property], initial[property], `hostile ${property} differs`);

  // Caller-owned CSS tests the existing public class prop, not a new style prop
  // or a production style workaround. It is inactive for the first comparison.
  await evaluate(`(() => {
    const style = document.createElement('style');
    style.id = 'layer-reset-test-caller-css';
    style.textContent = ':where(#layer-reset-example) .layer-reset-caller {font-style:oblique;letter-spacing:3px;text-align:end;--step-connector-gap:43px;--_astryx-text-overflow-wrap:anywhere}';
    document.head.append(style);
    window.layerResetActivations = [];
    document.addEventListener('click', e => {
      const id = e.target.closest('button')?.id;
      if (id?.startsWith('layer-reset-')) layerResetActivations.push({id,trusted:e.isTrusted});
    }, {capture:true});
  })()`);

  await open();
  // Intentionally fails against the unfixed Dialog: do not substitute inherited
  // hostile values for the pinned body baseline to make this pass.
  await baseline();

  await enter('layer-reset-theme');
  await waitFor(`${root}.dataset.alternateTheme === 'true'`);
  await settled();
  const alternate = await baseline();
  for (const property of ['fontFamily','fontSize','fontWeight','lineHeight','color'])
    assert.notEqual(alternate[property], initial[property], `live body token update: ${property}`);
  assert.equal(await evaluate(`!!${modal}`), true, 'theme control works while modal remains open');

  await mouse('layer-reset-class');
  await waitFor(`${modal}.classList.contains('layer-reset-caller')`);
  await settled();
  await probe(modal, 'layer-reset-modal', {...alternate,fontStyle:'oblique',letterSpacing:'3px',textAlign:'end'}, ['43px','anywhere']);
  await probe(inline, 'layer-reset-inline', alternate);
  await enter('layer-reset-theme');
  await waitFor(`${root}.dataset.alternateTheme === 'false'`);
  await settled();
  await probe(modal, 'layer-reset-modal', {...initial,fontStyle:'oblique',letterSpacing:'3px',textAlign:'end'}, ['43px','anywhere']);
  await probe(inline, 'layer-reset-inline', initial);

  await enter('layer-reset-class');
  await waitFor(`!${modal}.classList.contains('layer-reset-caller')`);
  await settled();
  await baseline();
  await hide();
  await open();
  await baseline();
  await mouse('layer-reset-theme');
  await waitFor(`${root}.dataset.alternateTheme === 'true'`);
  await settled();
  await baseline();
  await hide();
  await open();
  compare(await baseline(), alternate, 'reopen retains reactive local theme');
  assert.equal(await evaluate(`${modal}.classList.contains('layer-reset-caller')`), false, 'class reset-off survives reopen');
  await hide();
  const activations = await evaluate('layerResetActivations');
  assert.deepEqual(activations.map(event => event.id), [
    'layer-reset-open', 'layer-reset-theme', 'layer-reset-class',
    'layer-reset-theme', 'layer-reset-class', 'layer-reset-hide',
    'layer-reset-open', 'layer-reset-theme', 'layer-reset-hide',
    'layer-reset-open', 'layer-reset-hide',
  ], 'every requested activation occurred exactly once');
  assert.equal(activations.every(event => event.trusted), true, 'all fixture actions are native trusted activations');
  assert.deepEqual(exceptions, []);
  console.log('Layer reset source contract: modal/inline typography, named channels, local tokens, caller overrides and reopen');
});
