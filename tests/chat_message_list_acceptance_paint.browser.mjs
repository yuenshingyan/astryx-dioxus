import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {withTarget} from './card_metrics.mjs';

// Invoke with node, against an already compiled showcase and an existing CDP
// browser. This suite neither starts a server nor builds/installs anything.
assert.ok(process.env.SHOWCASE_URL, 'SHOWCASE_URL must identify the compiled showcase');
const showcaseUrl = new URL(process.env.SHOWCASE_URL);
assert.ok(showcaseUrl.protocol === 'http:' && ['127.0.0.1', 'localhost', '[::1]'].includes(showcaseUrl.hostname),
  'SHOWCASE_URL must be a local offline HTTP showcase');
const reference = readFileSync(new URL(
  './fixtures/chat-message-list-acceptance/reference.html', import.meta.url,
), 'utf8');
const cases = [
  {name: 'Basic / fixed-height', example: 'basic', selector: '#chat-list-showcase', width: 600, height: 480, contextHeight: 480},
  {name: 'Basic / auto-height', example: 'basic', selector: '#chat-list-showcase', width: 600, height: 480},
  // Capture includes the overflow, rather than clipping it to the 180px context.
  {name: 'Basic / overflow', example: 'basic', selector: '#chat-list-showcase', width: 600, height: 480, contextHeight: 180},
  ...['compact', 'balanced', 'spacious', 'compact'].map((density, index) => ({
    name: `Density / ${index === 3 ? 'compact, gap=5 (local extension)' : density}`,
    example: 'density', selector: '#chat-list-density [role="log"]', index,
    density, gap: index === 3 ? '5' : null, width: 500, height: 400,
  })),
  {name: 'Full Featured', example: 'full', selector: '#chat-list-full-featured', width: 500, height: 1000},
];

async function present({settings, scheme, reference}) {
  // Capture the real live subtree. Preserve preexisting native Range endpoints
  // across capture-only reparenting; never construct syntax data from expectations.
  window.__chatPaintRestore?.();
  document.getElementById('chat-list-paint-capture')?.remove();
  const {width, height, contextHeight, example} = settings;
  const stage = document.createElement('div');
  stage.id = 'chat-list-paint-capture';
  stage.style.cssText = `position:fixed;left:0;top:0;z-index:2147483647;` +
    `width:${width}px;height:${height}px;overflow:visible;direction:ltr;` +
    `color-scheme:${scheme};background:light-dark(#fff,#262626);` +
    `color:light-dark(#000,#fff);font-family:Figtree,-apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,Helvetica,Arial,sans-serif;` +
    `font-size:14px;font-weight:400;line-height:1.4286;-webkit-font-smoothing:antialiased;`;
  document.body.append(stage);
  const contextCss = `display:flex;flex-direction:column;align-items:stretch;` +
    `width:100%;max-width:${width}px;height:${contextHeight == null ? 'auto' : contextHeight + 'px'};` +
    (example === 'full' ? 'justify-content:center;' : '');
  let doc, container, list;
  if (reference !== null) {
    // Only font-face declarations cross into the reference document. No port
    // selectors, tokens, computed styles or component DOM cross this boundary.
    const faces = [];
    for (const sheet of document.styleSheets) {
      for (const rule of sheet.cssRules) {
        if (rule instanceof CSSFontFaceRule) faces.push(rule.cssText);
      }
    }
    if (!faces.length) throw new Error('Shared Figtree font-face asset not found');
    const frame = document.createElement('iframe');
    frame.style.cssText = `display:block;width:${width}px;height:${height}px;border:0;`;
    const loaded = new Promise(resolve => frame.onload = resolve);
    frame.srcdoc = `<!doctype html><html lang="en" style="color-scheme:${scheme}"><head>` +
      `<base href="${location.href}"><style>${faces.join('\n')}</style></head>` +
      `<body style="background:light-dark(#fff,#262626);color:light-dark(#000,#fff)">${reference}</body></html>`;
    stage.append(frame);
    await loaded;
    doc = frame.contentDocument;
    container = doc.createElement('div');
    container.style.cssText = contextCss + 'font-size:14px;font-weight:400;line-height:1.4286;';
    // Basic's original VStack uses height:100%; the fixed/overflow audit
    // cases give that percentage a definite parent height. Auto remains auto.
    const wrapper = doc.createElement('div');
    wrapper.style.cssText = example === 'basic'
      ? `display:flex;flex-direction:column;max-width:600px;height:100%;`
      : example === 'density'
        ? 'display:flex;flex-direction:column;flex:1;min-height:0;'
        : 'display:flex;flex-direction:column;max-width:500px;justify-content:center;';
    wrapper.append(doc.querySelector(`template[data-example="${example}"]`).content.cloneNode(true));
    container.append(wrapper);
    doc.body.append(container);
    list = wrapper.querySelector('.ref-list');
    if (example === 'density') {
      list.dataset.density = settings.density;
      if (settings.gap !== null) list.dataset.gap = settings.gap;
    }
    for (const slot of list.querySelectorAll('[data-avatar]')) {
      slot.append(doc.querySelector('template[data-piece="avatar"]').content.cloneNode(true));
    }
    for (const slot of list.querySelectorAll('[data-time]')) {
      const meta = doc.createElement('div');
      meta.className = 'ref-meta';
      const stamp = doc.createElement('span');
      const time = doc.createElement('time');
      time.dateTime = slot.dataset.time;
      time.textContent = new Intl.DateTimeFormat('en-US', {hour: 'numeric', minute: '2-digit'})
        .format(new Date(slot.dataset.time));
      stamp.append(time);
      meta.append(stamp);
      if (slot.dataset.status) {
        const separator = doc.createElement('span');
        separator.textContent = '·';
        const status = doc.createElement('span');
        status.className = 'ref-status';
        status.title = slot.dataset.status;
        status.setAttribute('aria-label', `Message ${slot.dataset.status.toLowerCase()}`);
        status.append(doc.querySelector('template[data-piece="status-icon"]').content.cloneNode(true));
        const label = doc.createElement('span');
        label.textContent = slot.dataset.status;
        status.append(label);
        meta.append(separator, status);
      }
      slot.append(meta);
    }
    // Fixed seven-line source snippet, using the pinned tokenizer's ordered
    // TSX rules for the token kinds present here. Not the port tokenizer.
    for (const code of list.querySelectorAll('[data-source-code]')) {
      const source = code.textContent;
      code.replaceChildren();
      const pattern = /('(?:[^'\\]|\\.)*')|\b(const)\b|\b(useReducer)(?=\s*\()|([+\-*/%=!<>&|^~?:]+)|([{}()\[\];,.])/g;
      for (const text of source.split('\n')) {
        const line = doc.createElement('div');
        line.className = 'ref-code-line';
        const content = doc.createElement('span');
        content.dir = 'auto';
        // Original auto mode selects native ranges in this Chromium context.
        // Keep one text node per line; token-span fragmentation changes glyph positions.
        const textNode = doc.createTextNode(text);
        content.append(textNode);
        const registry = doc.defaultView.CSS?.highlights;
        const NativeHighlight = doc.defaultView.Highlight;
        if (!registry || !NativeHighlight) throw new Error('Pinned native highlight mode is unavailable');
        for (const match of text.matchAll(pattern)) {
          const kind = match[1] ? 'string' : match[2] ? 'keyword' : match[3] ? 'function' : match[4] ? 'operator' : 'punctuation';
          const name = `ref-code-${kind}`;
          const highlight = registry.get(name) ?? new NativeHighlight();
          const range = doc.createRange();
          range.setStart(textNode, match.index);
          range.setEnd(textNode, match.index + match[0].length);
          highlight.add(range);
          registry.set(name, highlight);
        }
        line.append(content);
        code.append(line);
      }
    }
  } else {
    stage.dataset.astryxTheme = 'neutral';
    doc = document;
    list = document.querySelectorAll(settings.selector)[settings.index ?? 0];
    if (!list) throw new Error(`Missing actual named list: ${settings.selector} / ${settings.index ?? 0}`);
    const ranges = [];
    for (const highlight of document.defaultView.CSS?.highlights?.values() ?? []) {
      for (const range of highlight) {
        if (list.contains(range.startContainer) && list.contains(range.endContainer)) {
          ranges.push({range, start: range.startContainer, from: range.startOffset,
            end: range.endContainer, to: range.endOffset});
        }
      }
    }
    const restoreRanges = () => {
      for (const {range, start, from, end, to} of ranges) {
        range.setStart(start, from);
        range.setEnd(end, to);
      }
    };
    container = document.createElement('div');
    container.style.cssText = contextCss;
    const wrapper = document.createElement('div');
    wrapper.style.cssText = example === 'basic'
      ? 'display:flex;flex-direction:column;max-width:600px;height:100%;'
      : example === 'density'
        ? 'display:flex;flex-direction:column;flex:1;min-height:0;'
        : 'display:flex;flex-direction:column;max-width:500px;justify-content:center;';
    const placeholder = document.createComment('restore live named ChatMessageList');
    list.before(placeholder);
    window.__chatPaintRestore = () => {
      placeholder.replaceWith(list);
      restoreRanges();
      delete window.__chatPaintRestore;
    };
    wrapper.append(list);
    container.append(wrapper);
    stage.append(container);
    restoreRanges();
  }
  await Promise.all([400, 500, 700].map(weight => doc.fonts.load(`${weight} 14px Figtree`)));
  await doc.fonts.ready;
  if (![...doc.fonts].some(face => face.family === 'Figtree' && face.status === 'loaded')) {
    throw new Error('Figtree did not load');
  }
  window.scrollTo({left: 0, top: 0, behavior: 'instant'});
  await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
  const box = element => {
    const rect = element.getBoundingClientRect();
    return [rect.x, rect.y, rect.width, rect.height];
  };
  // Ref iframe origin and candidate stage origin are both exactly (0,0).
  // Fail rather than silently cropping transcript paint outside the capture.
  const escaped = [...list.querySelectorAll('article,.ref-message,.ref-system,.astryx-chat-system-message')]
    .filter(node => {
      const rect = node.getBoundingClientRect();
      return rect.left < 0 || rect.top < 0 || rect.right > width || rect.bottom > height;
    }).map(node => ({text: node.textContent, box: box(node)}));
  const bubbles = [...list.querySelectorAll('.ref-bubble,.astryx-chat-message-bubble')].map(node => {
    const style = doc.defaultView.getComputedStyle(node);
    return {box: box(node), background: style.backgroundColor, radius: style.borderRadius,
      width: style.width, maxWidth: style.maxWidth, boxSizing: style.boxSizing};
  });
  const codeBlocks = [...list.querySelectorAll('.ref-code,.astryx-code-block')].map(node => {
    const button = node.querySelector('button');
    const svg = button?.querySelector('svg');
    const line = node.querySelector('.astryx-code-block__source,.ref-code-line>span');
    const lineStyle = line && doc.defaultView.getComputedStyle(line);
    const charRects = [];
    if (line?.firstChild?.nodeType === Node.TEXT_NODE) {
      for (let index = 0; index < Math.min(14, line.firstChild.length); index += 1) {
        const range = doc.createRange();
        range.setStart(line.firstChild, index);
        range.setEnd(line.firstChild, index + 1);
        const rect = range.getBoundingClientRect();
        charRects.push([rect.x, rect.y, rect.width, rect.height]);
      }
    }
    return {box: box(node), button: button && box(button), svg: svg && box(svg),
      color: button && doc.defaultView.getComputedStyle(button).color,
      artwork: svg?.outerHTML, firstLine: line?.outerHTML, charRects,
      lineStyle: lineStyle && {font: lineStyle.font, color: lineStyle.color,
        kerning: lineStyle.fontKerning, spacing: lineStyle.letterSpacing,
        smoothing: lineStyle.webkitFontSmoothing, ligatures: lineStyle.fontVariantLigatures,
        punctuation: doc.defaultView.getComputedStyle(line, '::highlight(astryx-code-punctuation)').color,
        refPunctuation: doc.defaultView.getComputedStyle(line, '::highlight(ref-code-punctuation)').color}};
  });
  return {list: box(list), rows: [...list.querySelectorAll('article')].map(box), bubbles, codeBlocks, escaped,
    origin: [visualViewport.pageLeft, visualViewport.pageTop]};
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

const budget = setTimeout(() => {
  console.error('ChatMessageList paint suite exceeded its unchanged 75-second budget');
  process.exit(1);
}, 75_000);
try {
  await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
    await send('Network.enable');
    // Same offline boundary as the existing primitive harness: pinned replay
    // is embedded, font assets come from the local compiled showcase.
    await send('Network.setBlockedURLs', {urls: ['https://*']});
    await send('Emulation.setTimezoneOverride', {timezoneId: 'UTC'});
    await send('Emulation.setLocaleOverride', {locale: 'en-US'});
    await send('Page.navigate', {url: process.env.SHOWCASE_URL});
    await send('Page.bringToFront');
    await waitFor(`document.readyState==='complete' && document.querySelector('#chat-list-full-featured code') && document.querySelectorAll('#chat-list-density [role="log"]').length===4 && document.querySelector('#chat-list-showcase').textContent.includes('2:30 PM')`);
    await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 1100, y: 0});
    assert.equal(await evaluate('getComputedStyle(document.documentElement).fontSize'), '16px');
    assert.equal(await evaluate('Intl.DateTimeFormat().resolvedOptions().timeZone'), 'UTC');
    const failures = [];
    for (const settings of cases) {
      for (const scheme of ['light', 'dark']) {
        const clip = {x: 0, y: 0, width: settings.width, height: settings.height, scale: 1};
        const capture = async html => {
          const geometry = await evaluate(`(${present})(${JSON.stringify({settings, scheme, reference: html})})`);
          assert.deepEqual(geometry.origin, [0, 0], 'capture origin');
          const {data} = await send('Page.captureScreenshot', {format: 'png', fromSurface: true, clip});
          return {geometry, data};
        };
        const expected = await capture(reference);
        const actual = await capture(null);
        const mismatch = await evaluate(`(${comparePixels})(${JSON.stringify(expected.data)}, ${JSON.stringify(actual.data)}, ${JSON.stringify(clip)})`);
        const record = {name: `${settings.name} / ${scheme}`, clip, expected: expected.geometry, actual: actual.geometry, mismatch};
        console.log(JSON.stringify(record));
        if (mismatch !== null || expected.geometry.escaped.length || actual.geometry.escaped.length ||
            JSON.stringify(expected.geometry.list) !== JSON.stringify(actual.geometry.list) ||
            JSON.stringify(expected.geometry.rows) !== JSON.stringify(actual.geometry.rows)) failures.push(record);
      }
    }
    await evaluate(`window.__chatPaintRestore?.();document.getElementById('chat-list-paint-capture')?.remove()`);
    assert.deepEqual(exceptions, []);
    assert.deepEqual(failures, [], 'Exact pinned-source replay mismatch (not independently executed React paint)');
    console.log('ChatMessageList: 16 exact light/dark source-replay rasters passed; not independent React acceptance');
  });
} finally {
  clearTimeout(budget);
}
