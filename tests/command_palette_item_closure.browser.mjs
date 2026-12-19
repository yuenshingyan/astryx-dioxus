import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {withTarget} from './card_metrics.mjs';

const reference = readFileSync(new URL(
  './fixtures/command-palette-item/reference.html', import.meta.url,
), 'utf8');
assert.ok(process.env.SHOWCASE_URL, 'SHOWCASE_URL must identify the compiled showcase');
const clip = {x: 0, y: 0, width: 320, height: 360, scale: 1};

function present({example, scheme, clip, reference}) {
  document.getElementById('command-palette-item-capture')?.remove();
  const stage = document.createElement('div');
  stage.id = 'command-palette-item-capture';
  stage.style.cssText = `position:fixed;inset:0 auto auto 0;z-index:2147483647;display:block;` +
    `width:${clip.width}px;height:${clip.height}px;overflow:hidden;direction:ltr;` +
    `color-scheme:${scheme};font-weight:400;line-height:normal;`;
  if (reference !== null) {
    stage.style.background = 'light-dark(#fff, #262626)';
    stage.innerHTML = reference;
    stage.append(stage.querySelector(`template[data-example="${example}"]`).content.cloneNode(true));
    const list = stage.lastElementChild;
    if (example === 'inline') {
      const named = navigator.userAgentData?.platform?.trim();
      const apple = named && named.toLowerCase() !== 'unknown' ? /mac/i.test(named) : /Mac|iPhone|iPad|iPod/.test(navigator.platform);
      for (const [label, shortcut] of [['Save File','mod+s'],['Find in Files','mod+shift+f'],['Command Palette','mod+shift+p'],['Toggle Terminal','ctrl+`'],['Toggle Sidebar','mod+b']]) {
        const row=document.createElement('div');row.className='reference-item';
        const text=document.createElement('span');text.className='reference-label';text.textContent=label;row.append(text);
        const keys=document.createElement('span');keys.className='reference-keys';
        for (const key of shortcut.split('+')) {const badge=document.createElement('kbd');badge.textContent=key==='mod'?(apple?'⌘':'Ctrl'):key==='ctrl'?(apple?'⌃':'Ctrl'):key==='shift'?(apple?'⇧':'Shift'):key.toUpperCase();keys.append(badge);}
        row.append(keys);list.append(row);
      }
    } else if (example === 'states') {
      for (let index=0;index<8;index++) {const row=document.createElement('div');row.className='reference-item';row.textContent=`State ${index}`;if(index&1)row.dataset.highlighted='highlighted';if(index&2)row.dataset.selected='selected';if(index&4)row.dataset.disabled='disabled';list.append(row);}
    }
  } else {
    stage.dataset.astryxTheme = 'neutral';
    stage.style.background = 'var(--color-background-surface)';
    const list = document.querySelector(example === 'inline' ? '#command-palette-item-inline .astryx-command-palette-list' : '#command-palette-item-basic .astryx-command-palette-list').cloneNode(true);
    if (example === 'states') {
      const sample=list.firstElementChild.cloneNode(true);list.replaceChildren();
      for(let index=0;index<8;index++){const row=sample.cloneNode(true);row.textContent=`State ${index}`;for(const name of ['highlighted','selected','disabled'])row.removeAttribute('data-'+name);row.removeAttribute('aria-disabled');row.removeAttribute('data-astryx-press');if(index&1)row.dataset.highlighted='highlighted';if(index&2)row.dataset.selected='selected';if(index&4){row.dataset.disabled='disabled';row.setAttribute('aria-disabled','true');}list.append(row);}
    }
    stage.append(list);
  }
  document.body.append(stage);
  window.scrollTo({left: 0, top: 0, behavior: 'instant'});
  const {width, height} = stage.lastElementChild.getBoundingClientRect();
  return [width, height];
}

async function comparePixels(reference, actual, {width, height}) {
  async function decode(data) {
    const image = new Image();
    image.src = `data:image/png;base64,${data}`;
    await image.decode();
    if (image.width !== width || image.height !== height) {
      throw new Error(`Unexpected raster dimensions: ${image.width}×${image.height}`);
    }
    const context = new OffscreenCanvas(width, height).getContext('2d');
    context.drawImage(image, 0, 0);
    return context.getImageData(0, 0, width, height).data;
  }

  const [expected, observed] = await Promise.all([decode(reference), decode(actual)]);
  const background = expected[0];
  if (!expected.some((value, i) => i % 4 === 0 && value !== background)) {
    return {missingReferencePaint: true};
  }
  const index = expected.findIndex((value, i) => value !== observed[i]);
  if (index === -1) return null;
  const pixel = Math.floor(index / 4);
  return {x: pixel % width, y: Math.floor(pixel / width), channel: index % 4,
    expected: expected[index], actual: observed[index]};
}

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL});
  await send('Page.bringToFront');
  await waitFor(`document.querySelectorAll('#command-palette-item-basic [role=option]').length===4 && document.querySelectorAll('#command-palette-item-inline [role=option]').length===5 && document.readyState==='complete'`);
  // Keep hover overlays out of both captures.
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: clip.width + 32, y: 0});
  assert.equal(await evaluate('getComputedStyle(document.documentElement).fontSize'), '16px');
  for (const size of [12, 14]) {
    assert.equal(await evaluate(`document.fonts.load('400 ${size}px Figtree', 'Go to Home')
      .then(faces => faces.some(face => face.family === 'Figtree' && face.status === 'loaded'))`), true);
  }

  assert.equal(await evaluate(`document.fonts.load('500 12px Figtree', 'Ctrl').then(faces=>faces.some(face=>face.status==='loaded'))`),true);
  for (const example of ['basic', 'inline', 'states']) {
    for (const scheme of ['light', 'dark']) {
      const name = `${example} / ${scheme}`;
      const capture = async html => {
        const settings = {example, scheme, clip, reference: html};
        const size = await evaluate(`(${present})(${JSON.stringify(settings)})`);
        assert.ok(size[0] === clip.width && size[1] > 0 && size[1] < clip.height,
          `${name}: list must fit capture clip (${size.join('×')})`);
        const origin = await evaluate(`new Promise(resolve => requestAnimationFrame(() =>
          requestAnimationFrame(() => resolve([visualViewport.pageLeft, visualViewport.pageTop]))))`);
        assert.deepEqual(origin, [clip.x, clip.y], `${name}: capture origin`);
        const {data} = await send('Page.captureScreenshot', {format: 'png', fromSurface: true, clip});
        return {size, data};
      };
      const expected = await capture(reference);
      const actual = await capture(null);
      assert.deepEqual(actual.size, expected.size, `${name}: list dimensions`);
      const mismatch = await evaluate(
        `(${comparePixels})(${JSON.stringify(expected.data)}, ${JSON.stringify(actual.data)}, ${JSON.stringify(clip)})`,
      );
      assert.equal(mismatch, null, `${name}: pinned-source raster ${JSON.stringify(mismatch)}`);
    }
  }
  assert.deepEqual(exceptions, []);
  console.log('CommandPaletteItem: Basic, actual inline Text/Kbd recipe and8 visual states match6 exact light/dark source-replay rasters (not independently executed React paint)');
});
