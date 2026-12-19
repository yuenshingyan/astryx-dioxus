import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';

assert.ok(process.env.TEXT_URL, 'managed compiled Text example is required');
const sourceUrl = path => readFile(new URL(path, import.meta.url)).then(bytes =>
  `data:text/javascript;base64,${bytes.toString('base64')}`);
const helpers = await sourceUrl('../src/layer/anchor_name.js');
const presentation = await sourceUrl('../src/layer/truncation_presentation_module.js');

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await evaluate(`(async () => {
    window.anchorNames = await import(${JSON.stringify(helpers)});
    window.presentation = await import(${JSON.stringify(presentation)});
    window.anchor = document.createElement('button');
    anchor.textContent = 'Shared anchor'; document.body.append(anchor);
    window.read = () => anchorNames.readAnchorNames(anchor);
  })()`);
  assert.deepEqual(await evaluate('read()'), []);
  await evaluate(`anchor.style.setProperty('anchor-name', '--one')`);
  assert.deepEqual(await evaluate('read()'), ['--one']);
  await evaluate(`anchor.style.setProperty('anchor-name', '  --one , --two  , --three ')`);
  assert.deepEqual(await evaluate('read()'), ['--one','--two','--three']);
  await evaluate(`anchorNames.writeAnchorNames(anchor, ['--a','--b'])`);
  assert.equal(await evaluate(`anchor.style.getPropertyValue('anchor-name')`), '--a, --b');
  await evaluate(`anchorNames.writeAnchorNames(anchor, [])`);
  assert.deepEqual(await evaluate('read()'), []);
  assert.equal(await evaluate(`anchor.style.getPropertyValue('anchor-name')`), '');
  await evaluate(`anchorNames.addAnchorName(anchor, '--a'); anchorNames.addAnchorName(anchor, '--b'); anchorNames.addAnchorName(anchor, '--a')`);
  assert.deepEqual(await evaluate('read()'), ['--a','--b']);
  await evaluate(`window.styleChanges = 0; window.observer = new MutationObserver(records => styleChanges += records.length);
    window.writes = () => styleChanges + observer.takeRecords().length;
    observer.observe(anchor,{attributes:true,attributeFilter:['style']});
    anchorNames.addAnchorName(anchor, '--a'); anchorNames.removeAnchorName(anchor, '--missing')`);
  assert.equal(await evaluate('writes()'), 0, 'idempotent add and absent remove do not invalidate style');
  await evaluate(`anchorNames.removeAnchorName(anchor, '--a')`);
  assert.equal(await evaluate('writes()'), 1, 'present removal performs one style write');
  assert.deepEqual(await evaluate('read()'), ['--b']);
  await evaluate(`observer.disconnect(); anchorNames.addAnchorName(anchor, '--c'); anchorNames.removeAnchorName(anchor, '--b')`);
  assert.deepEqual(await evaluate('read()'), ['--c']);
  await evaluate(`anchorNames.removeAnchorName(anchor, '--c')`);
  assert.equal(await evaluate(`anchor.style.getPropertyValue('anchor-name')`), '');

  await evaluate(`anchor.style.setProperty('anchor-name', 'none', 'important')`);
  assert.deepEqual(await evaluate('read()'), [], 'CSS none is the empty alternative, not a list item');
  await evaluate(`anchorNames.addAnchorName(anchor, '--owned')`);
  assert.deepEqual(await evaluate('read()'), ['--owned'], 'adding to inline none writes a valid CSS list');
  assert.equal(await evaluate(`anchor.style.getPropertyPriority('anchor-name')`), 'important');
  await evaluate(`anchorNames.writeAnchorNames(anchor, ['--app','--owned-a','--owned-b']); anchorNames.removeAnchorName(anchor, '--owned-a')`);
  assert.deepEqual(await evaluate('read()'), ['--app','--owned-b']);
  assert.equal(await evaluate(`anchor.style.getPropertyPriority('anchor-name')`), 'important');
  await evaluate(`anchor.style.setProperty('anchor-name', '--app, --owned-b, --later', 'important'); anchorNames.removeAnchorName(anchor, '--owned-b')`);
  assert.deepEqual(await evaluate('read()'), ['--app','--later'], 'cleanup retains later application names');
  await evaluate(`window.frame = document.createElement('iframe'); document.body.append(frame);
    window.foreign = frame.contentDocument.createElement('button'); frame.contentDocument.body.append(foreign);
    foreign.style.setProperty('anchor-name', '--frame-app', 'important'); anchorNames.addAnchorName(foreign, '--frame-layer')`);
  assert.deepEqual(await evaluate('anchorNames.readAnchorNames(foreign)'), ['--frame-app','--frame-layer']);
  assert.equal(await evaluate(`foreign.style.getPropertyPriority('anchor-name')`), 'important');
  await evaluate(`anchorNames.removeAnchorName(foreign,'--frame-layer'); frame.remove()`);

  // Actual generated Layer module and native top-layer surfaces, not mock styles.
  await evaluate(`anchor.style.setProperty('anchor-name','--app','important');
    window.tips = ['a','b'].map(name => { const tip=document.createElement('div'); tip.id='anchor-tip-'+name;
      tip.setAttribute('popover','manual'); tip.textContent='Layer '+name; document.body.append(tip); return tip; });
    window.layers = tips.map(tip => presentation.createLayerPresentation(anchor,tip,'below'));
    layers.forEach(layer=>layer.show());`);
  const names = await evaluate('tips.map(tip=>tip.style.positionAnchor)');
  assert.equal(new Set(names).size, 2);
  assert.deepEqual(await evaluate('read()'), ['--app',...names]);
  assert.equal(await evaluate(`anchor.style.getPropertyPriority('anchor-name')`), 'important');
  await evaluate('layers[0].hide()');
  assert.deepEqual(await evaluate('read()'), ['--app',names[1]], 'closing one layer retains its sibling anchor');
  await evaluate(`anchor.style.setProperty('anchor-name', anchor.style.getPropertyValue('anchor-name')+', --later','important'); layers[0].dispose()`);
  assert.deepEqual(await evaluate('read()'), ['--app',names[1],'--later']);
  await evaluate('layers[1].hide(); layers[1].dispose()');
  assert.deepEqual(await evaluate('read()'), ['--app','--later']);
  assert.equal(await evaluate('tips.every(tip=>!tip.isConnected)'), true);

  // Compiled Dioxus Text -> Tooltip -> demand-loaded generated Layer asset.
  await send('Page.navigate',{url:process.env.TEXT_URL});
  await waitFor(`document.querySelector('#tx-truncation [data-text-pattern="truncation"]')`);
  await evaluate('document.fonts.ready');
  await evaluate(`window.realAnchor = document.querySelector('#tx-truncation [data-text-pattern="truncation"]');
    realAnchor.style.setProperty('anchor-name','--application-one, --application-two','important');
    realAnchor.scrollIntoView({block:'center'});`);
  const point = await evaluate(`(() => {const r=realAnchor.getBoundingClientRect(); return {x:r.x+r.width/2,y:r.y+r.height/2};})()`);
  await send('Input.dispatchMouseEvent',{type:'mouseMoved',...point});
  const shown = `document.querySelector('.astryx-truncation-tooltip:popover-open')`;
  await waitFor(shown);
  const bound = await evaluate(`(() => {const tip=${shown}; return {name:tip.style.positionAnchor,
    names:realAnchor.style.getPropertyValue('anchor-name').split(',').map(x=>x.trim()),priority:realAnchor.style.getPropertyPriority('anchor-name')};})()`);
  assert.deepEqual(bound.names, ['--application-one','--application-two',bound.name]);
  assert.equal(bound.priority, 'important', 'compiled asset preserves application priority while shown');
  await evaluate(`realAnchor.style.setProperty('anchor-name',realAnchor.style.getPropertyValue('anchor-name')+', --application-later','important')`);
  await send('Input.dispatchMouseEvent',{type:'mouseMoved',x:1190,y:10});
  await waitFor(`!${shown}`);
  await waitFor(`!realAnchor.style.getPropertyValue('anchor-name').split(',').map(x=>x.trim()).includes(${JSON.stringify(bound.name)})`);
  assert.deepEqual(await evaluate(`realAnchor.style.getPropertyValue('anchor-name').split(',').map(x=>x.trim())`),
    ['--application-one','--application-two','--application-later']);
  assert.equal(await evaluate(`realAnchor.style.getPropertyPriority('anchor-name')`), 'important');
  assert.deepEqual(exceptions, []);
  console.log('Layer anchor names: real CSS list/no-op/priority/composition cleanup and compiled demand-loaded Text presentation passed');
});
