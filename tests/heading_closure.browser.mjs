// Serve heading_patterns (HEADING_URL) or the coordinator's showcase (SHOWCASE_URL).
// Uses owned CDP targets only.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {openTextPage} from './internal/text_cdp.mjs';

const reference = readFileSync(new URL('./fixtures/heading-closure/reference.html', import.meta.url), 'utf8');
const recipeReference = readFileSync(new URL('./fixtures/heading-source-reference.html', import.meta.url), 'utf8');
const types = [null, 'display-1', 'display-2', 'display-3', 'closure-hero'];
const weights = [null, 'normal', 'medium', 'semibold', 'bold'];
const clip = {x: 0, y: 0, width: 1920, height: 1600, scale: 1};
const page = await openTextPage();

function present(referenceHtml, scheme, themed, types, weights) {
  document.getElementById('heading-closure-capture')?.remove();
  const host = document.createElement('div');
  host.id = 'heading-closure-capture';
  host.style.cssText = `position:fixed;left:0;top:0;z-index:2147483647;width:1920px;height:1600px;` +
    `overflow:hidden;direction:ltr;color-scheme:${scheme};background:${scheme === 'light' ? '#fff' : '#181818'};` +
    `font-family:Figtree,sans-serif;--font-family-heading:Figtree,sans-serif;`;
  document.body.append(host);
  if (referenceHtml !== null) {
    const shadow = host.attachShadow({mode: 'open'});
    shadow.innerHTML = referenceHtml;
    const grid = shadow.querySelector('main');
    grid.classList.toggle('themed', themed);
    for (const [typeIndex, type] of types.entries()) {
      for (const [weightIndex, weight] of weights.entries()) {
        for (let level = 1; level <= 6; level++) {
          const heading = document.createElement('h' + level);
          heading.textContent = 'Heading Ag 123';
          heading.dataset.closureCase = `${typeIndex}-${weightIndex}-${level}`;
          if (type) heading.dataset.type = type;
          if (weight) heading.dataset.weight = weight;
          grid.append(heading);
        }
      }
    }
  } else {
    // A div avoids the showcase's global main margin/padding/max-width rules.
    const grid = document.createElement('div');
    grid.style.cssText = 'display:grid;grid-template-columns:repeat(6,320px);grid-auto-rows:64px';
    for (const heading of document.querySelectorAll('#heading-closure-matrix > .astryx-heading')) {
      grid.append(heading.cloneNode(true));
    }
    host.append(grid);
    if (themed) {
      for (const level of [1, 3, 4, 5, 6]) {
        host.style.setProperty(`--text-heading-${level}-weight`, '650');
      }
      host.style.setProperty('--text-display-2-weight', '450');
      host.style.setProperty('--text-display-3-weight', '450');
      host.style.setProperty('--text-heading-2-size', '30px');
      host.style.setProperty('--text-heading-2-weight', '500');
      host.style.setProperty('--text-display-1-size', '46px');
      host.style.setProperty('--text-display-1-weight', '600');
      for (const [name, value] of [['normal', 450], ['medium', 550], ['semibold', 650], ['bold', 750]]) {
        host.style.setProperty('--font-weight-' + name, value);
      }
      const style = document.createElement('style');
      style.textContent = '#heading-closure-capture .astryx-heading[data-type="closure-hero"]' +
        '{font-size:31px;line-height:1.2}' +
        '#heading-closure-capture .astryx-heading[data-type="closure-hero"]:not([data-weight]){font-weight:500}';
      host.append(style);
    }
  }
  const root = host.shadowRoot ?? host;
  return [...root.querySelectorAll('[data-closure-case]')].map(e => ({
    key: e.dataset.closureCase, tag: e.tagName, type: e.dataset.type ?? null,
    weight: e.dataset.weight ?? null, text: e.textContent,
  }));
}

// Independent reference declarations transcribed from pinned Heading + Text styles.
function presentTreatments(isReference, scheme) {
  document.getElementById('heading-closure-capture')?.remove();
  const host = document.createElement('div');
  host.id = 'heading-closure-capture';
  host.style.cssText = `position:fixed;left:0;top:0;z-index:2147483647;width:1920px;height:1600px;overflow:hidden;` +
    `color-scheme:${scheme};background:${scheme === 'light' ? '#fff' : '#181818'};` +
    'color:rgb(90,60,120);font-family:Figtree,sans-serif;--font-family-heading:Figtree,sans-serif;';
  document.body.append(host);
  const root = isReference ? host.attachShadow({mode:'open'}) : host;
  const style = document.createElement('style');
  style.textContent = isReference ? `
    h2 {margin:0;font-family:Figtree,sans-serif;font-size:20px;line-height:1.4;font-weight:600;
      color:light-dark(#0A1317,#DFE2E5);display:block;overflow-wrap:break-word}
  ` : '#heading-closure-capture [data-color="closure-brand"]{color:rgb(12,100,90)}';
  root.append(style);
  const grid = document.createElement('div');
  grid.style.cssText = 'display:grid;grid-template-columns:repeat(6,320px);grid-auto-rows:96px';
  root.append(grid);
  const cases = [];
  const add = (key, text, css = '') => cases.push({key, text, css});
  const short = 'Heading Ag 123';
  const long = 'Heading Ag 123 long wrapping words for layout';
  const colors = {
    primary:'light-dark(#0A1317,#DFE2E5)', secondary:'light-dark(#4E606F,#AAAFB5)',
    disabled:'light-dark(#A4B0BC,#6F747C)', placeholder:'light-dark(#4E606F,#AAAFB5)',
    accent:'light-dark(#0064E0,#3E9EFB)', inherit:'inherit',
    'closure-unknown':'light-dark(#0A1317,#DFE2E5)', 'closure-brand':'rgb(12,100,90)',
  };
  for (const [name, color] of Object.entries(colors)) add('color-' + name, short, `color:${color}`);
  const single = 'overflow:hidden;text-overflow:ellipsis;white-space:nowrap;display:block;word-break:break-all';
  const multi = 'overflow:hidden;display:-webkit-box;-webkit-box-orient:vertical;-webkit-line-clamp:2;word-break:normal;overflow-wrap:break-word';
  const cap = 'text-box-edge:cap alphabetic;text-box-trim:trim-both;display:block';
  for (const [name, css] of [['inline','display:inline'],['block','display:block'],
    ['single',single],['multi',multi],['capsize',cap],['cap-multi',multi+';'+cap]]) {
    add('display-' + name, long, css);
  }
  for (const dir of ['ltr','rtl']) {
    for (const justify of ['start','center','end']) {
      add(`justify-${dir}-${justify}`, short, `direction:${dir};text-align:${justify}`);
    }
  }
  for (const wrap of ['wrap','nowrap','balance','pretty']) add('wrap-' + wrap, long, 'text-wrap:' + wrap);
  for (const lines of [1,2]) {
    for (const name of ['default','all','word']) {
      const word = name === 'all' || (name === 'default' && lines === 1)
        ? 'word-break:break-all' : 'word-break:normal;overflow-wrap:break-word';
      add(`break-${lines}-${name}`, 'Heading abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ words',
        (lines === 1 ? single : multi) + ';' + word);
    }
  }
  const probes = [...document.querySelectorAll('#heading-treatment-matrix > .astryx-heading')];
  if (probes.length !== cases.length) throw new Error('Missing actual treatment props');
  for (const record of cases) {
    const cell = document.createElement('div');
    cell.style.cssText = 'width:320px;height:96px;overflow:hidden;text-align:start;direction:ltr';
    const heading = isReference ? document.createElement('h2') :
      probes.find(e => e.dataset.treatment === record.key).cloneNode(true);
    if (isReference) {
      heading.textContent = record.text;
      heading.dataset.treatment = record.key;
      heading.style.cssText = record.css;
    }
    heading.style.width = '280px';
    cell.append(heading);
    grid.append(cell);
  }
  return [...root.querySelectorAll('[data-treatment]')].map(e => ({key:e.dataset.treatment, text:e.textContent}));
}

// Source-derived paint references, isolated from production CSS. Card text uses
// the documented responsive recipe; the pin's TSX itself is only a single card.
function presentClosureSubset(isReference, scheme, kind, width) {
  document.getElementById('heading-closure-capture')?.remove();
  const host = document.createElement('div');
  host.id = 'heading-closure-capture';
  host.style.cssText = `position:fixed;left:0;top:0;z-index:2147483647;width:1920px;height:1600px;overflow:hidden;` +
    `color-scheme:${scheme};background:${scheme === 'light' ? '#fff' : '#181818'};` +
    'font-family:Figtree,sans-serif;--font-family-heading:Figtree,sans-serif;';
  document.body.append(host);
  const root = isReference ? host.attachShadow({mode:'open'}) : host;
  const style = document.createElement('style');
  style.textContent = `h2,h3,p {margin:0;font-family:Figtree,sans-serif;color:light-dark(#0A1317,#DFE2E5);` +
    `display:block;overflow-wrap:break-word}h2{font-size:20px;line-height:1.4;font-weight:600}` +
    `h3{font-size:17px;line-height:1.4118;font-weight:600}p{font-size:14px;line-height:1.4286;font-weight:400}`;
  if (isReference) root.append(style);
  const single = 'overflow:hidden;text-overflow:ellipsis;white-space:nowrap;display:block;word-break:break-all';
  const multi = 'overflow:hidden;display:-webkit-box;-webkit-box-orient:vertical;-webkit-line-clamp:2;word-break:normal;overflow-wrap:break-word';
  const text = 'Heading Ag 123 long wrapping words for layout';
  const records = kind === 'decoration' ? [
    ['default','h2',text,''], ['explicit-false','h2',text,''],
    ['capsize','h2',text,'text-box-edge:cap alphabetic;text-box-trim:trim-both;display:block'],
    ['strike','h2',text,'text-decoration:line-through'],
    ['single','h2',text,single], ['multi','h2',text,multi],
  ] : [
    ['title-0','h3','Quarterly planning and priorities for the product team',single],
    ['description-0','p','Review the proposed milestones, ownership changes, and delivery risks ahead of the next planning session with the product and design teams.',multi],
    ['title-1','h3','Research findings from the latest onboarding interviews',single],
    ['description-1','p','Read the interview summaries and identify where new workspace members need clearer guidance when they set up their first project.',multi],
    ['title-2','h3','Release readiness and changes for the next workspace update',single],
    ['description-2','p','Check the rollout schedule, known issues, and support notes before sharing the update with workspace administrators.',multi],
  ];
  const actual = kind === 'decoration'
    ? [...document.querySelectorAll('#heading-decoration-matrix > .astryx-heading')]
    : [...document.querySelectorAll('#heading-card-grid .astryx-card')].flatMap(card =>
      [card.querySelector('h3'),card.querySelector('.astryx-text')]);
  if (actual.length !== 6) throw new Error('Missing actual closure props');
  const grid = document.createElement('div');
  grid.style.cssText = 'display:grid;grid-template-columns:repeat(6,320px);grid-auto-rows:160px';
  root.append(grid);
  return records.map(([key, tag, text, css], i) => {
    const cell = document.createElement('div');
    cell.style.cssText = 'width:320px;height:160px;overflow:hidden;direction:ltr;text-align:start';
    const e = isReference ? document.createElement(tag) : actual[i].cloneNode(true);
    if (isReference) { e.textContent = text; e.style.cssText = css; }
    e.style.width = width + 'px';
    cell.append(e); grid.append(cell);
    return {key,text:e.textContent};
  });
}

// Compare the complete three assigned recipes, including supporting text, gaps,
// frame borders and clipping. At 240px, use the port's documented shrink adapter;
// 300px preserves the pin's fixed truncation frame width.
function presentRecipes(referenceHtml, scheme) {
  document.getElementById('heading-closure-capture')?.remove();
  const host = document.createElement('div');
  host.id = 'heading-closure-capture';
  host.style.cssText = `position:fixed;left:0;top:0;z-index:2147483647;width:1920px;height:1600px;overflow:hidden;` +
    `color-scheme:${scheme};background:${scheme === 'light' ? '#fff' : '#181818'};` +
    'font-family:Figtree,sans-serif;--font-family-heading:Figtree,sans-serif;';
  document.body.append(host);
  const source = referenceHtml === null ? document : new DOMParser().parseFromString(referenceHtml, 'text/html');
  const root = referenceHtml === null ? host : host.attachShadow({mode:'open'});
  if (referenceHtml !== null) {
    root.append(source.querySelector('style').cloneNode(true));
    const adapter = document.createElement('style');
    adapter.textContent = '#heading-truncation > div{width:min(300px,100%) !important}';
    root.append(adapter);
  }
  const grid = document.createElement('div');
  grid.style.cssText = 'display:grid;grid-template-columns:repeat(6,320px);grid-auto-rows:500px';
  root.append(grid);
  const metadata = [];
  for (const width of [300,240]) {
    for (const id of ['heading-showcase','heading-page','heading-truncation']) {
      const section = source.querySelector('#' + id).cloneNode(true);
      section.style.width = width + 'px';
      // Exclude the showcase shell's global section margin, not recipe spacing.
      section.style.margin = '0';
      const cell = document.createElement('div');
      cell.style.cssText = 'width:320px;height:500px;overflow:hidden;direction:ltr;text-align:start';
      cell.append(section); grid.append(cell);
      const sectionStyle = getComputedStyle(section);
      if (sectionStyle.marginBlockStart !== '0px' || sectionStyle.marginBlockEnd !== '0px') {
        throw new Error('Recipe capture must exclude showcase shell section margins');
      }
      metadata.push({id,width,headings:[...section.querySelectorAll('h1,h2,h3,h4,h5,h6')]
        .map(e => ({tag:e.tagName,text:e.textContent,color:getComputedStyle(e).color})),
        supporting:[...section.querySelectorAll('.text,.astryx-text')]
          .map(e => ({text:e.textContent,color:getComputedStyle(e).color}))});
    }
  }
  return metadata;
}

async function comparePixels(expectedPng, actualPng, {width, height}, rows = 25, cellHeight = 64) {
  async function decode(png) {
    const image = new Image();
    image.src = 'data:image/png;base64,' + png;
    await image.decode();
    if (image.width !== width || image.height !== height) throw new Error('Capture dimensions differ');
    const context = new OffscreenCanvas(width, height).getContext('2d');
    context.drawImage(image, 0, 0);
    return context.getImageData(0, 0, width, height).data;
  }
  const [expected, actual] = await Promise.all([decode(expectedPng), decode(actualPng)]);
  const background = expected.slice((width * height - 1) * 4);
  // Reject blank reference cells, not just a globally nonblank image.
  for (let row = 0; row < rows; row++) {
    for (let column = 0; column < 6; column++) {
      let painted = false;
      for (let y = row * cellHeight; y < (row + 1) * cellHeight && !painted; y++) {
        for (let x = column * 320; x < (column + 1) * 320 && !painted; x++) {
          const offset = (y * width + x) * 4;
          painted = background.some((value, channel) => expected[offset + channel] !== value);
        }
      }
      if (!painted) return {blankReferenceCell: [row, column]};
    }
  }
  const index = expected.findIndex((value, i) => value !== actual[i]);
  return index < 0 ? null : {
    x: Math.floor(index / 4) % width, y: Math.floor(index / 4 / width),
    channel: index % 4, expected: expected[index], actual: actual[index],
  };
}

try {
  await page.send('Emulation.setDeviceMetricsOverride', {width: clip.width, height: clip.height, deviceScaleFactor: 1, mobile: false});
  await page.send('Page.navigate', {
    url: process.env.SHOWCASE_URL ?? process.env.HEADING_URL ?? 'http://127.0.0.1:8086',
  });
  await page.waitFor('document.querySelectorAll("#heading-closure-matrix > .astryx-heading").length === 150');
  assert.equal(await page.evaluate('getComputedStyle(document.documentElement).fontSize'), '16px');
  assert.ok(await page.evaluate(`document.fonts.load('400 42px Figtree').then(faces => faces.some(face => face.family === 'Figtree'))`));
  for (const scheme of ['light', 'dark']) {
    await page.send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-color-scheme', value: scheme}]});
    for (const themed of [false, true]) {
      const capture = async html => {
        const metadata = await page.evaluate(`(${present})(${JSON.stringify(html)},${JSON.stringify(scheme)},${themed},${JSON.stringify(types)},${JSON.stringify(weights)})`);
        assert.equal(metadata.length, 150);
        await page.evaluate(`document.fonts.ready.then(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))`);
        const {data} = await page.send('Page.captureScreenshot', {format: 'png', clip, captureBeyondViewport: false});
        return {metadata, data};
      };
      const expected = await capture(reference);
      const actual = await capture(null);
      assert.deepEqual(actual.metadata, expected.metadata, 'every type/weight preserves each native h1–h6');
      const mismatch = await page.evaluate(`(${comparePixels})(${JSON.stringify(expected.data)},${JSON.stringify(actual.data)},${JSON.stringify(clip)})`);
      assert.equal(mismatch, null, `${scheme} themed=${themed}: pinned-source 150-cell RGBA comparison ${JSON.stringify(mismatch)}`);
    }
  }
  await page.waitFor('document.querySelectorAll("#heading-treatment-matrix > .astryx-heading").length === 30');
  for (const scheme of ['light', 'dark']) {
    await page.send('Emulation.setEmulatedMedia', {features:[{name:'prefers-color-scheme',value:scheme}]});
    const captures = [];
    for (const isReference of [true, false]) {
      const metadata = await page.evaluate(`(${presentTreatments})(${isReference},${JSON.stringify(scheme)})`);
      assert.equal(metadata.length, 30);
      await page.evaluate('document.fonts.ready.then(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))');
      const {data} = await page.send('Page.captureScreenshot', {format:'png',clip,captureBeyondViewport:false});
      captures.push({metadata,data});
    }
    assert.deepEqual(captures[1].metadata, captures[0].metadata);
    const mismatch = await page.evaluate(`(${comparePixels})(${JSON.stringify(captures[0].data)},${JSON.stringify(captures[1].data)},${JSON.stringify(clip)},5,96)`);
    assert.equal(mismatch, null, `${scheme}: 30 color/display/RTL/wrap/word-break cells RGBA comparison ${JSON.stringify(mismatch)}`);
  }
  await page.waitFor('document.querySelectorAll("#heading-decoration-matrix > .astryx-heading").length === 6');
  assert.ok(await page.evaluate(`CSS.supports('text-box-trim','trim-both') && CSS.supports('text-box-edge','cap alphabetic')`),
    'optical-trim paint comparison requires a browser with text-box-trim support');
  for (const scheme of ['light','dark']) {
    await page.send('Emulation.setEmulatedMedia', {features:[{name:'prefers-color-scheme',value:scheme}]});
    for (const [kind,width] of [['decoration',160],['card-text',218],['card-text',268]]) {
      const captures = [];
      for (const isReference of [true,false]) {
        const metadata = await page.evaluate(`(${presentClosureSubset})(${isReference},${JSON.stringify(scheme)},${JSON.stringify(kind)},${width})`);
        await page.evaluate('document.fonts.ready.then(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))');
        const {data} = await page.send('Page.captureScreenshot', {format:'png',clip,captureBeyondViewport:false});
        captures.push({metadata,data});
      }
      assert.deepEqual(captures[1].metadata,captures[0].metadata);
      const mismatch = await page.evaluate(`(${comparePixels})(${JSON.stringify(captures[0].data)},${JSON.stringify(captures[1].data)},${JSON.stringify(clip)},1,160)`);
      assert.equal(mismatch,null,`${scheme} ${kind} width=${width}: exact source-derived RGBA comparison ${JSON.stringify(mismatch)}`);
    }
  }
  for (const scheme of ['light','dark']) {
    await page.send('Emulation.setEmulatedMedia', {features:[{name:'prefers-color-scheme',value:scheme}]});
    const captures = [];
    for (const html of [recipeReference,null]) {
      const metadata = await page.evaluate(`(${presentRecipes})(${JSON.stringify(html)},${JSON.stringify(scheme)})`);
      assert.equal(metadata.length,6);
      await page.evaluate('document.fonts.ready.then(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))');
      const {data} = await page.send('Page.captureScreenshot', {format:'png',clip,captureBeyondViewport:false});
      captures.push({metadata,data});
    }
    assert.deepEqual(captures[1].metadata,captures[0].metadata, 'assigned recipe native headings and supporting text match the reference');
    const mismatch = await page.evaluate(`(${comparePixels})(${JSON.stringify(captures[0].data)},${JSON.stringify(captures[1].data)},${JSON.stringify(clip)},1,500)`);
    assert.equal(mismatch,null,`${scheme}: showcase/page hierarchy/truncation at 300px and 240px exact RGBA comparison ${JSON.stringify(mismatch)}`);
  }
  assert.deepEqual(page.errors, []);
  console.log('PASS Heading closure: semantic matrix and exact source-derived raster comparisons including showcase, page hierarchy and truncation');
} finally {
  await page.close();
}
