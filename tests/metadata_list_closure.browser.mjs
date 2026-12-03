import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Independent, offline paint replay of Meta Astryx 476a3153417dbf75c565f7df05b0784e94ddd59e.
// Sources: packages/core/src/MetadataList/{MetadataList,MetadataListItem}.tsx;
// packages/cli/assets/templates/blocks/components/MetadataList/MetadataList{Basic,
// Collapsible,Horizontal,MultiColumn}Metadata.tsx and MetadataListShowcase.tsx;
// Token/Token.tsx; HStack/HStack.tsx; Stack/{Stack.tsx,stack.stylex.ts};
// theme/tokens.stylex.ts; reset.css;
// packages/themes/neutral/src/{neutralTheme.ts,neutralPalettes.generated.ts}.
// Literal token resolutions below deliberately do not use the port's CSS classes
// or variables. This is a source replay, not an executed upstream React build.
const referenceStyle = `
[data-list-reference] { color:light-dark(#000,#fff); background:light-dark(#fff,#1b1b1b); }
[data-list-reference] > div { display:flex; flex-direction:column; }
[data-list-reference] dl { margin:0; padding:0; display:grid;
  grid-template-columns:auto minmax(0,1fr); gap:0.5rem 1rem; align-items:baseline; }
[data-list-reference] :is(dt,dd) { margin:0; padding:0; min-height:24px;
  font-size:0.875rem; line-height:1.4286; word-break:break-word; }
[data-list-reference] dt { color:light-dark(#474747,#9e9e9e); font-weight:500;
  display:flex; align-items:center; gap:0.5rem; }
[data-list-reference] dd { color:light-dark(#000,#fff); }
[data-list-reference] dl.horizontal { display:flex; flex-direction:row; flex-wrap:wrap; gap:1rem; }
[data-list-reference] .horizontal > div { display:flex; flex-direction:column; gap:0.125rem; }
[data-list-reference] .horizontal :is(dt,dd) { min-height:auto; }
[data-list-reference] .horizontal dt { word-break:normal; }
[data-list-reference] dl.multi { grid-template-columns:repeat(auto-fill,minmax(280px,1fr));
  gap:1rem; align-items:normal; }
[data-list-reference] .multi > div { display:flex; flex-direction:column; gap:0.125rem; }
[data-list-reference] .multi :is(dt,dd) { min-height:auto; }
[data-list-reference] .multi dt { word-break:normal; }
[data-list-reference] .tags { display:flex; flex-direction:row; align-items:stretch; gap:0.25rem; }
[data-list-reference] .token { display:inline-flex; align-items:center; gap:0.25rem;
  padding:0 0.5rem; border:0 none; border-radius:0.375rem; font-family:inherit;
  font-size:0.75rem; line-height:1.6667; font-weight:500; white-space:nowrap;
  text-decoration:none; max-width:100%; overflow:hidden; height:24px;
  background-color:light-dark(#0000000f,#ffffff1a); color:light-dark(#000,#fff); }
[data-list-reference] .token > span { overflow:hidden; text-overflow:ellipsis;
  white-space:nowrap; min-width:0; unicode-bidi:isolate; }
[data-list-reference] button { appearance:none; background-color:transparent;
  border-width:0; border-style:none; padding:0.5rem 0; cursor:pointer;
  color:light-dark(#1b1b1b,#f1f1f1); font-size:0.875rem; line-height:1.4286;
  font-weight:500; font-family:inherit; text-align:start; align-self:flex-start; }
`;
const simpleRows = [['Name', 'MetadataList'], ['Status', 'Active'], ['Owner', 'Joey']];
const allRows = [...simpleRows, ['Created', 'Jan 15, 2026'], ['Updated', 'Mar 26, 2026'], ['Priority', 'Tier 1']];
const examples = {
  MetadataListShowcase: {id: 'metadata-list-showcase', rows: simpleRows},
  MetadataListMultiColumnMetadata: {id: 'metadata-list-multi', rows: [
    ...simpleRows, ['Created', 'Jan 15, 2026'], ['Tags', 'componentxds'], ['Priority', 'Tier 1'],
  ]},
  MetadataListBasicMetadata: {id: 'metadata-list-basic', rows: simpleRows},
  MetadataListCollapsibleMetadata: {id: 'metadata-list-collapsible', rows: allRows},
  MetadataListHorizontalMetadata: {id: 'metadata-list-horizontal', rows: [
    ['Status', 'Active'], ['Type', 'Premium'], ['Owner', 'Joey'], ['Created', 'Jan 15, 2026'],
  ]},
};

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8135'});
  await waitFor(`document.querySelector('#metadata-list-collapsible button')`);
  await send('Emulation.setDeviceMetricsOverride', {
    width: 800, height: 800, deviceScaleFactor: 1, mobile: false,
  });
  assert.ok(await evaluate(`(async () => {
    const regular = await document.fonts.load('400 14px Figtree');
    const medium = await document.fonts.load('500 14px Figtree');
    await document.fonts.ready;
    return regular.length > 0 && medium.length > 0;
  })()`), 'captures require the bundled Figtree, not fallback fonts');

  await evaluate(`(() => {
    document.documentElement.style.fontSize = '16px';
    const style = document.createElement('style');
    style.textContent = ${JSON.stringify(referenceStyle)};
    document.head.append(style);
    const targets = Object.fromEntries(Object.entries(${JSON.stringify(examples)})
      .map(([name, {id}]) => [name, document.getElementById(id)]));
    const frame = document.createElement('div');
    frame.dataset.astryxTheme = 'neutral';
    frame.dir = 'ltr';
    frame.style.cssText = 'position:fixed;z-index:2147483647;left:16px;top:16px;' +
      'box-sizing:border-box;padding:16px;font:400 16px/1.5 Figtree,sans-serif;' +
      '-webkit-font-smoothing:antialiased;color:var(--color-text-primary);' +
      'background-color:var(--color-background-card)';
    // Dioxus delegates events at its mount root. Keep relocated live lists
    // inside their original ancestors so disclosure clicks still reach it.
    targets.MetadataListBasicMetadata.parentElement.append(frame);
    window.captureMetadataList = async ({name, rows, width, scheme, isReference, isExpanded}) => {
      const isHorizontal = name === 'MetadataListHorizontalMetadata';
      const isMulti = name === 'MetadataListMultiColumnMetadata';
      const isCollapsible = name === 'MetadataListCollapsibleMetadata';
      frame.toggleAttribute('data-list-reference', isReference);
      frame.style.width = width + 'px';
      frame.style.height = 'auto';
      frame.style.colorScheme = scheme;
      if (isReference) {
        const root = document.createElement('div');
        const dl = document.createElement('dl');
        if (isHorizontal) dl.className = 'horizontal';
        if (isMulti) dl.className = 'multi';
        const visible = isCollapsible && !isExpanded ? rows.slice(0, 3) : rows;
        for (const [label, value] of visible) {
          const term = document.createElement('dt');
          const definition = document.createElement('dd');
          term.textContent = label;
          definition.textContent = value;
          if (isMulti && label === 'Tags') {
            const stack = document.createElement('div');
            stack.className = 'tags';
            for (const text of ['component', 'xds']) {
              const token = document.createElement('span');
              token.className = 'token';
              const tokenLabel = document.createElement('span');
              tokenLabel.textContent = text;
              token.append(tokenLabel);
              stack.append(token);
            }
            definition.replaceChildren(stack);
          }
          if (isHorizontal || isMulti) {
            const item = document.createElement('div');
            item.append(term, definition);
            dl.append(item);
          } else dl.append(term, definition);
        }
        root.append(dl);
        if (isCollapsible) {
          const toggle = document.createElement('button');
          toggle.textContent = isExpanded ? 'Show less' : 'Show more';
          root.append(toggle);
        }
        frame.replaceChildren(root);
      } else {
        frame.replaceChildren(targets[name]);
        const toggle = frame.querySelector('button');
        if (toggle && (toggle.getAttribute('aria-expanded') === 'true') !== isExpanded) {
          toggle.click();
          // Wait for the requested reactive state, not just a fixed paint delay.
          for (let tick = 0; tick < 120 &&
            (toggle.getAttribute('aria-expanded') === 'true') !== isExpanded; tick++) {
            await new Promise(resolve => requestAnimationFrame(resolve));
          }
        }
        if (toggle) {
          if ((toggle.getAttribute('aria-expanded') === 'true') !== isExpanded) {
            throw new Error(name + ': disclosure did not reach expanded=' + isExpanded);
          }
          toggle.blur();
        }
      }
      // Move the pointer off both arms, and wait for reactive layout and paint.
      await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
      const height = Math.ceil(frame.getBoundingClientRect().height);
      frame.style.height = height + 'px';
      const box = el => {
        const r = el.getBoundingClientRect();
        return [r.x - 16, r.y - 16, r.width, r.height];
      };
      return {
        height,
        geometry: [...frame.querySelectorAll('dl,dt,dd,button')].map(box),
        tokenGeometry: [...frame.querySelectorAll('.token,.astryx-token')].map(box),
        itemGeometry: [...frame.querySelectorAll('dl > div')].map(box),
        rows: [...frame.querySelectorAll('dt')].map(dt => [dt.textContent, dt.nextElementSibling.textContent]),
        hasOverflow: frame.scrollWidth > frame.clientWidth || frame.scrollHeight > frame.clientHeight,
      };
    };
  })()`);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 790, y: 790});

  const capture = async (params, label) => {
    const result = await evaluate(`captureMetadataList(${JSON.stringify(params)})`);
    assert.equal(result.hasOverflow, false, `${label}: no clipped capture content`);
    assert.ok(result.height > 32 && result.height + 16 <= 800, `${label}: capture fits viewport`);
    const {data} = await send('Page.captureScreenshot', {
      format: 'png', fromSurface: true,
      clip: {x: 16, y: 16, width: params.width, height: result.height, scale: 1},
    });
    const png = Buffer.from(data, 'base64');
    assert.equal(png.readUInt32BE(16), params.width, `${label}: PNG width`);
    assert.equal(png.readUInt32BE(20), result.height, `${label}: PNG height`);
    return {...result, png};
  };

  for (const [name, {rows}] of Object.entries(examples)) {
    for (const scheme of ['light', 'dark']) {
      // The pin deliberately has a 280px minimum track, not a fluid phone track.
      const widths = name === 'MetadataListMultiColumnMetadata' ? [600, 280] : [420, 180];
      for (const contentWidth of widths) {
        for (const isExpanded of name === 'MetadataListCollapsibleMetadata' ? [false, true] : [false]) {
          const label = `${name}, ${scheme}, ${contentWidth}px, expanded=${isExpanded}`;
          const params = {name, rows, scheme, width: contentWidth + 32, isExpanded};
          const reference = await capture({...params, isReference: true}, label + ' reference');
          const actual = await capture({...params, isReference: false}, label + ' port');
          const expectedRows = name === 'MetadataListCollapsibleMetadata' && !isExpanded ? rows.slice(0, 3) : rows;
          assert.deepEqual(actual.rows, expectedRows, `${label}: exact visible term/definition pairs`);
          assert.deepEqual(actual.geometry, reference.geometry, `${label}: all row and toggle boxes`);
          assert.deepEqual(actual.tokenGeometry, reference.tokenGeometry, `${label}: token boxes and gap`);
          assert.deepEqual(actual.itemGeometry, reference.itemGeometry, `${label}: grid item boxes`);
          if (name === 'MetadataListMultiColumnMetadata') {
            assert.equal(actual.tokenGeometry.length, 2, `${label}: both real tokens captured`);
            assert.equal(actual.tokenGeometry[1][0] - actual.tokenGeometry[0][0] - actual.tokenGeometry[0][2],
              4, `${label}: HStack one-step token gap`);
            assert.equal(actual.itemGeometry[0][1] === actual.itemGeometry[1][1], contentWidth === 600,
              `${label}: two columns at 600px and one at 280px`);
          }
          assert.equal(actual.height, reference.height, `${label}: capture height`);
          assert.ok(actual.png.equals(reference.png), `${label}: PNG differs from pinned-source replay`);
          if (name === 'MetadataListHorizontalMetadata') {
            const first = actual.geometry[1];
            const last = actual.geometry[7];
            assert.equal(last[1] > first[1], contentWidth === 180, `${label}: compact inline / wrapped rows`);
          }
        }
      }
    }
  }
  assert.deepEqual(exceptions, []);
  console.log('MetadataList: all five examples match pinned-source PNGs in light/dark at two widths, including Multi-Column token paint and grid');
});
