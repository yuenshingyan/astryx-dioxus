// Offline Heading contract. Run with the shared browser lock; own target only.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {openTextPage} from './internal/text_cdp.mjs';
const page = await openTextPage();
const fixture = await openTextPage();
const url = process.env.SHOWCASE_URL ?? process.env.HEADING_URL ?? 'http://127.0.0.1:8086';
const selectors = ['#heading-showcase', '#heading-page', '#heading-card', '#heading-truncation', '#text-heading-levels'];
const describe = `JSON.stringify([...document.querySelectorAll('${selectors.map(s=>s+' h1,'+s+' h2,'+s+' h3,'+s+' h4,'+s+' h5,'+s+' h6').join(',')}')].map(e=>{const s=getComputedStyle(e),r=e.getBoundingClientRect();return {text:e.textContent,tag:e.tagName,width:r.width,height:r.height,font:s.fontSize,leading:s.lineHeight,weight:s.fontWeight,family:s.fontFamily,color:s.color,display:s.display,wrap:s.overflowWrap,word:s.wordBreak,white:s.whiteSpace,ellipsis:s.textOverflow,clamp:s.webkitLineClamp}}))`;
async function checkRecipes() {
  const recipes = await page.evaluate(`(() => {
    const page = document.querySelector('#heading-page');
    const showcase = document.querySelector('#heading-showcase');
    return {
      showcase: [...showcase.children].map(e => ({tag:e.tagName, text:e.textContent})),
      page: [...page.children].map(group => ({
        tag:group.firstElementChild.tagName, heading:group.firstElementChild.textContent,
        text:group.lastElementChild.textContent, breaks:group.querySelectorAll('br').length,
        supporting:group.lastElementChild.classList.contains('astryx-text--type-supporting'),
        display:getComputedStyle(group.lastElementChild).display,
      })),
      truncation: ['heading-single','heading-multi'].map(id => {
        const e = document.getElementById(id), s = getComputedStyle(e);
        const height = e.getBoundingClientRect().height;
        const original = e.style.webkitLineClamp;
        e.style.webkitLineClamp = 'none';
        const fullHeight = e.getBoundingClientRect().height;
        e.style.webkitLineClamp = original;
        return {tag:e.tagName, text:e.textContent, overflow:s.overflowY,
          ellipsis:s.textOverflow, clamp:s.webkitLineClamp,
          lines:height / parseFloat(s.lineHeight), horizontal:e.scrollWidth > e.clientWidth,
          vertical:fullHeight > height};
      }),
    };
  })()`);
  assert.deepEqual(recipes.showcase, Array.from({length:6}, (_,i) =>
    ({tag:'H' + (i+1),text:'Heading Level ' + (i+1)})), 'Heading showcase metadata has its six-level example');
  assert.deepEqual(recipes.page, [
    {tag:'H1',heading:'Dashboard Overview',text:'Last updated 5 minutes ago',breaks:0,supporting:true,display:'block'},
    {tag:'H2',heading:'Recent Activity',text:"Here's what's been happening in your workspace.",breaks:0,supporting:false,display:'block'},
    {tag:'H3',heading:'Today',text:'• Project Alpha updated• 3 new comments• Task completed',breaks:2,supporting:false,display:'block'},
  ], 'page hierarchy preserves h1–h3 and their supporting/body text');
  const [single,multi] = recipes.truncation;
  assert.equal(single.tag, 'H2');
  assert.equal(single.text, 'Very Long Heading That Will Be Truncated To One Line With Ellipsis');
  assert.equal(single.overflow, 'hidden');
  assert.equal(single.ellipsis, 'ellipsis');
  assert.ok(single.horizontal && Math.abs(single.lines - 1) < 0.05, 'single-line example actually clips overflowing text');
  assert.equal(multi.tag, 'H2');
  assert.equal(multi.text, 'Very Long Heading That Will Be Truncated To Two Lines To Keep Card Layout Compact');
  assert.equal(multi.overflow, 'hidden');
  assert.equal(multi.clamp, '2');
  assert.ok(multi.vertical && Math.abs(multi.lines - 2) < 0.05, 'multi-line example actually clips after two lines');
}

async function checkCardGrid(columns) {
  const grid = await page.evaluate(`(() => {
    const root = document.querySelector('#heading-card-grid');
    const cards = [...root.querySelectorAll('.astryx-card')];
    return {
      label: document.getElementById(root.getAttribute('aria-labelledby')).textContent,
      documentWidth: document.documentElement.scrollWidth,
      viewportWidth: document.documentElement.clientWidth,
      cards: cards.map(card => {
        const heading = card.querySelector('h3');
        const description = card.querySelector('.astryx-text');
        const headingStyle = getComputedStyle(heading);
        const descStyle = getComputedStyle(description);
        const descriptionHeight = description.getBoundingClientRect().height;
        const clamp = descStyle.webkitLineClamp;
        const inlineClamp = description.style.webkitLineClamp;
        description.style.webkitLineClamp = 'none';
        const fullDescriptionHeight = description.getBoundingClientRect().height;
        description.style.webkitLineClamp = inlineClamp;
        const rect = card.getBoundingClientRect();
        return {
          left: rect.left, right: rect.right, top: rect.top, bottom: rect.bottom,
          headingEllipsis: headingStyle.textOverflow,
          headingClip: headingStyle.overflowX,
          headingOverflows: heading.scrollWidth > heading.clientWidth,
          headingLines: heading.getBoundingClientRect().height / parseFloat(headingStyle.lineHeight),
          descriptionClamp: clamp,
          descriptionClip: descStyle.overflowY,
          descriptionLines: descriptionHeight / parseFloat(descStyle.lineHeight),
          descriptionOverflows: fullDescriptionHeight > descriptionHeight,
        };
      }),
    };
  })()`);
  assert.equal(grid.label, 'Heading — Card Grid');
  assert.equal(grid.cards.length, 3);
  assert.ok(grid.documentWidth <= grid.viewportWidth, 'the preview must not scroll horizontally');
  for (const card of grid.cards) {
    assert.ok(card.left >= 0 && card.right <= grid.viewportWidth);
    assert.equal(card.headingEllipsis, 'ellipsis');
    assert.equal(card.headingClip, 'hidden');
    assert.ok(card.headingOverflows && Math.abs(card.headingLines - 1) < 0.05);
    assert.equal(card.descriptionClamp, '2');
    assert.equal(card.descriptionClip, 'hidden');
    assert.ok(card.descriptionOverflows && Math.abs(card.descriptionLines - 2) < 0.05);
  }
  for (let i = 1; i < grid.cards.length; i++) {
    const previous = grid.cards[i - 1], current = grid.cards[i];
    if (columns === 1) {
      assert.equal(current.left, previous.left);
      assert.ok(current.top > previous.bottom, 'cards stack at narrow widths');
    } else {
      assert.equal(current.top, previous.top);
      assert.ok(current.left > previous.right, 'cards share a row at wide widths');
    }
  }
}

try {
  await page.send('Emulation.setDeviceMetricsOverride', {width:1000,height:900,deviceScaleFactor:1,mobile:false});
  await fixture.send('Emulation.setDeviceMetricsOverride', {width:1000,height:900,deviceScaleFactor:1,mobile:false});
  await page.send('Page.addScriptToEvaluateOnNewDocument',{source:`window.headingWidthReads={};const d=Object.getOwnPropertyDescriptor(Element.prototype,'scrollWidth');Object.defineProperty(Element.prototype,'scrollWidth',{configurable:true,get(){if(this.id)window.headingWidthReads[this.id]=(window.headingWidthReads[this.id]||0)+1;return d.get.call(this)}});`});
  await page.send('Page.navigate', {url});
  await page.waitFor('document.querySelector("#heading-single") && document.fonts.status === "loaded"');
  let source = readFileSync(new URL('./fixtures/heading-source-reference.html', import.meta.url), 'utf8');
  const font = readFileSync(new URL('../assets/fonts/Figtree-latin.woff2', import.meta.url)).toString('base64');
  source = source.replace('</style>', `@font-face{font-family:Figtree;src:url(data:font/woff2;base64,${font});font-weight:300 900}</style>`);
  const tree = await fixture.send('Page.getFrameTree');
  await fixture.send('Page.setDocumentContent', {frameId:tree.frameTree.frame.id,html:source});
  await fixture.evaluate("document.fonts.load('600 24px Figtree').then(()=>document.fonts.ready).then(()=>true)");
  await page.evaluate("document.fonts.load('600 24px Figtree').then(()=>document.fonts.ready).then(()=>true)");
  for (const scheme of ['light','dark']) {
    await page.send('Emulation.setEmulatedMedia',{features:[{name:'prefers-color-scheme',value:scheme}]});
    await fixture.send('Emulation.setEmulatedMedia',{features:[{name:'prefers-color-scheme',value:scheme}]});
    await page.evaluate(`document.documentElement.style.colorScheme='${scheme}'`);
    await fixture.evaluate(`document.documentElement.style.colorScheme='${scheme}'`);
    const actual = JSON.parse(await page.evaluate(describe)), expected = JSON.parse(await fixture.evaluate(describe));
    assert.equal(actual.length,18); assert.equal(expected.length,18);
    for(let i=0;i<18;i++) {
      assert.ok(Math.abs(actual[i].width-expected[i].width)<.2,`${scheme} ${i} width ${JSON.stringify(actual[i])} != ${JSON.stringify(expected[i])}`);
      assert.ok(Math.abs(actual[i].height-expected[i].height)<.2,`${scheme} ${i} height`);
      delete actual[i].width;delete expected[i].width;delete actual[i].height;delete expected[i].height;
      assert.deepEqual(actual[i],expected[i],`${scheme} ${i}`);
    }
  }
  await checkCardGrid(3);
  await checkRecipes();
  assert.deepEqual(await page.evaluate(`['showcase','page','truncation'].map(id=>document.getElementById('heading-'+id).getAttribute('aria-label'))`),
    ['Heading', 'Heading — Page Hierarchy', 'Heading — Truncation']);
  await page.evaluate(`document.documentElement.dataset.astryxTheme='neutral'`);
  assert.deepEqual(await page.evaluate(`Array.from(document.querySelectorAll('#heading-showcase .astryx-heading')).map(e=>getComputedStyle(e).fontWeight)`),['600','600','700','700','600','600']);
  await page.evaluate(`delete document.documentElement.dataset.astryxTheme;const s=document.createElement('style');s.id='consumer-heading-style';s.textContent='.astryx-heading[data-type="hero"]{font-size:50px}.astryx-heading[data-color="brand"]{color:rgb(80,40,120)}';document.head.append(s)`);
  assert.equal(await page.evaluate(`getComputedStyle(document.querySelector('#heading-custom')).fontSize`),'50px');
  assert.equal(await page.evaluate(`getComputedStyle(document.querySelector('#heading-custom')).color`),'rgb(80, 40, 120)');
  await page.evaluate(`document.querySelector('#consumer-heading-style').remove()`);
  await page.send('Page.bringToFront');
  await page.waitFor(`document.querySelector('#heading-single')[Symbol.for('astryx.dioxus.truncation')]?.isTruncated`);
  assert.equal(await page.evaluate(`document.querySelectorAll('[role=tooltip]').length`),0);
  assert.equal(await page.evaluate(`!!document.querySelector('#heading-single[title],#heading-single[tabindex],#heading-single[aria-describedby]')`),false);
  const paint = await page.evaluate(`(()=>{const s=id=>getComputedStyle(document.getElementById(id));return {sizes:[0,1,2].map(i=>parseFloat(s('display-'+i).fontSize)),weight:s('heading-bold').fontWeight,custom:s('heading-custom').fontSize,baseline:s('heading-single').fontSize,cap:s('heading-capsize').display,inline:s('heading-inline').display,align:s('heading-treatment').textAlign,decoration:s('heading-treatment').textDecorationLine}})()`);
  assert.ok(paint.sizes[0]>paint.sizes[1]&&paint.sizes[1]>paint.sizes[2]);
  assert.equal(paint.weight,'700');assert.equal(paint.custom,paint.baseline);
  assert.equal(paint.cap,'block');assert.equal(paint.inline,'inline');assert.equal(paint.align,'end');assert.equal(paint.decoration,'line-through');
  const decoration = await page.evaluate(`(() => {
    return [...document.querySelectorAll('#heading-decoration-matrix > .astryx-heading')].map(e => {
      const s = getComputedStyle(e);
      return {key:e.dataset.decoration, trim:s.textBoxTrim, edge:s.textBoxEdge,
        decoration:s.textDecorationLine, clamp:s.webkitLineClamp,
        height:e.getBoundingClientRect().height};
    });
  })()`);
  assert.equal(decoration.length, 6);
  assert.equal(decoration[0].trim, 'none');
  assert.equal(decoration[0].decoration, 'none');
  assert.deepEqual({...decoration[1],key:'default'}, decoration[0], 'explicit false/zero equals omitted defaults');
  assert.equal(decoration[2].trim, 'trim-both');
  assert.equal(decoration[2].edge, 'cap alphabetic');
  assert.ok(decoration[2].height < decoration[0].height, 'Capsize optically trims the heading box');
  assert.equal(decoration[2].decoration, 'none', 'Capsize does not add strike');
  assert.equal(decoration[3].decoration, 'line-through');
  assert.equal(decoration[3].trim, 'none', 'strike does not enable Capsize');
  assert.equal(decoration[0].clamp, 'none');
  assert.equal(decoration[5].clamp, '2');
  assert.equal(await page.evaluate(`document.querySelector('#heading-outline').getAttribute('aria-level')`),'4');
  assert.equal(await page.evaluate(`document.querySelector('#heading-raw-outline').getAttribute('aria-level')`),'5');
  const ax = await page.send('Accessibility.getFullAXTree');
  const heading = name=>ax.nodes.find(n=>n.role?.value==='heading'&&n.name?.value===name);
  for(let level=1;level<=6;level++) assert.equal(heading('Heading Level '+level).properties.find(p=>p.name==='level').value.value,level);
  assert.equal(heading('Outline override').properties.find(p=>p.name==='level').value.value,4);
  assert.equal(heading('Caller outline').properties.find(p=>p.name==='level').value.value,5);
  assert.equal(heading('Hero title').properties.find(p=>p.name==='level').value.value,2);
  // Caller handlers run and the native mount is stable across clamp changes.
  await page.evaluate(`(()=>{const e=document.querySelector('#heading-reactive');window.headingRoot=e;for(const [name,type] of [['click',MouseEvent],['wheel',WheelEvent],['copy',ClipboardEvent],['animationstart',AnimationEvent],['transitionend',TransitionEvent],['dragstart',DragEvent]])e.dispatchEvent(new type(name,{bubbles:true}));const input=document.querySelector('#heading-input');input.value='edited';input.focus();document.querySelector('#heading-change').click()})()`);
  await page.waitFor(`document.querySelector('#heading-reactive').textContent.startsWith('Changed')`);
  assert.equal(await page.evaluate(`document.querySelector('#heading-events').textContent`),'6');
  assert.equal(await page.evaluate(`document.querySelector('#heading-mounts').textContent`),'1');
  assert.equal(await page.evaluate(`window.headingRoot===document.querySelector('#heading-reactive')`),true);
  assert.equal(await page.evaluate(`document.querySelector('#heading-input').value`),'edited');
  assert.equal(await page.evaluate(`document.activeElement.id`),'heading-input');
  // Heading's own anchor wiring, not a second copy of Text measurement.
  await page.evaluate(`document.activeElement.blur();document.querySelector('#heading-single').scrollIntoView({block:'center'})`);
  const point = await page.evaluate(`(()=>{const r=document.querySelector('#heading-single').getBoundingClientRect();return {x:r.x+10,y:r.y+10}})()`);
  await page.send('Input.dispatchMouseEvent',{type:'mouseMoved',...point});
  await page.waitFor(`!!document.querySelector('[role=tooltip]')`).catch(async error=>{console.error(await page.evaluate(`(()=>{const e=document.querySelector('#heading-single');return {answer:e[Symbol.for('astryx.dioxus.truncation')],rect:e.getBoundingClientRect().toJSON(),hit:document.elementFromPoint(${point.x},${point.y})?.outerHTML,reads:window.headingWidthReads,observed:[...(document[Symbol.for('astryx.dioxus.sharedResizeObserver')]?.callbacks.keys()||[])].map(e=>({id:e.id,connected:e.isConnected,cache:e[Symbol.for('astryx.dioxus.truncation')]}))}})()`));throw error;});
  assert.equal(await page.evaluate(`document.querySelector('[role=tooltip]').textContent`),'Very Long Heading That Will Be Truncated To One Line With Ellipsis');
  await page.waitFor(`document.querySelector('[role=tooltip]:popover-open')?.getAnimations().every(animation=>animation.playState==='finished')`);
  assert.equal(await page.evaluate(`document.querySelector('[role=tooltip]:popover-open').getBoundingClientRect().bottom < document.querySelector('#heading-single').getBoundingClientRect().top`), true, 'default tooltip placement is above');
  await page.send('Input.dispatchMouseEvent',{type:'mouseMoved',x:999,y:0});
  await page.send('Input.dispatchKeyEvent',{type:'keyDown',key:'Escape',code:'Escape'});
  await page.send('Input.dispatchKeyEvent',{type:'keyUp',key:'Escape',code:'Escape'});
  await page.waitFor(`!document.querySelector('[role=tooltip]:popover-open')`);
  assert.equal(await page.evaluate(`(()=>{const heading=document.querySelector('#heading-single');const ids=(heading.getAttribute('aria-describedby')||'').split(/\\s+/);return ids.some(id=>document.getElementById(id)?.matches('[role=tooltip]:not(:popover-open)'))})()`),true,'first-interest tooltip remains mounted and described after dismissal');
  assert.equal(await page.evaluate(`document.querySelector('#heading-multi')[Symbol.for('astryx.dioxus.truncation')].isTruncated`),true);
  assert.equal(await page.evaluate(`getComputedStyle(document.querySelector('#heading-multi')).webkitLineClamp`),'2');
  for (const [placement, dir, side] of [
    ['above', 'ltr', 'above'], ['below', 'ltr', 'below'],
    ['start', 'ltr', 'left'], ['start', 'rtl', 'right'],
    ['end', 'ltr', 'right'], ['end', 'rtl', 'left'],
  ]) {
    const selector = `#heading-placement-${placement}`;
    const point = await page.evaluate(`(() => {
      const heading = document.querySelector('${selector}');
      heading.style.marginLeft = '400px';
      heading.dir = '${dir}';
      heading.scrollIntoView({block:'center'});
      const r = heading.getBoundingClientRect();
      return {x:r.x+10, y:r.y+10};
    })()`);
    await page.send('Input.dispatchMouseEvent', {type:'mouseMoved', ...point});
    await page.waitFor(`document.querySelector('[role=tooltip]:popover-open')?.getAnimations().every(animation=>animation.playState==='finished')`);
    const {anchor, tip} = await page.evaluate(`(() => {
      const heading = document.querySelector('${selector}');
      const tooltip = document.querySelector('[role=tooltip]:popover-open');
      return {anchor:heading.getBoundingClientRect().toJSON(), tip:tooltip.getBoundingClientRect().toJSON()};
    })()`);
    const isOnSide = {above:tip.bottom < anchor.top, below:tip.top > anchor.bottom,
      left:tip.right < anchor.left, right:tip.left > anchor.right};
    assert.ok(isOnSide[side], `${dir} ${placement}: ${JSON.stringify({anchor, tip})}`);
    await page.send('Input.dispatchMouseEvent', {type:'mouseMoved', x:999, y:0});
    await page.send('Input.dispatchKeyEvent', {type:'keyDown', key:'Escape', code:'Escape'});
    await page.send('Input.dispatchKeyEvent', {type:'keyUp', key:'Escape', code:'Escape'});
    await page.waitFor(`!document.querySelector('[role=tooltip]:popover-open')`);
    await page.evaluate(`document.querySelector('${selector}').style.removeProperty('margin-left')`);
  }
  for (const dir of ['ltr', 'rtl']) {
    const offsets = await page.evaluate(`['start','center','end'].map(justify => {
      const heading = document.getElementById('heading-align-' + justify);
      heading.dir = '${dir}';
      const rect = heading.getBoundingClientRect();
      const text = heading.firstElementChild.getBoundingClientRect();
      return {left: text.left - rect.left, right: rect.right - text.right};
    })`);
    const [start, center, end] = offsets;
    const leading = dir === 'ltr' ? 'left' : 'right';
    const trailing = dir === 'ltr' ? 'right' : 'left';
    assert.ok(Math.abs(start[leading]) < 1, `${dir} start`);
    assert.ok(Math.abs(center.left - center.right) < 1, `${dir} center`);
    assert.ok(Math.abs(end[trailing]) < 1, `${dir} end`);
  }
  assert.equal(await page.evaluate(`window.headingWidthReads['heading-disabled-tip']||0`),0);
  assert.ok(await page.evaluate(`window.headingWidthReads['heading-single']||0`)>0);
  assert.equal(await page.evaluate(`!!document.querySelector('#heading-disabled-tip')[Symbol.for('astryx.dioxus.truncation')]`),false);
  const disabled = await page.evaluate(`(() => {
    const e = document.querySelector('#heading-disabled-tip');
    e.scrollIntoView({block:'center'});
    const r = e.getBoundingClientRect(), s = getComputedStyle(e);
    return {x:r.x+10,y:r.y+10,overflow:s.overflowX,ellipsis:s.textOverflow,
      clipped:e.scrollWidth > e.clientWidth};
  })()`);
  assert.equal(disabled.overflow, 'hidden');
  assert.equal(disabled.ellipsis, 'ellipsis');
  assert.equal(disabled.clipped, true, 'disabled tooltip must not disable clipping');
  await page.send('Input.dispatchMouseEvent', {type:'mouseMoved', x:disabled.x, y:disabled.y});
  await page.evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
  assert.equal(await page.evaluate(`!!document.querySelector('[role=tooltip]:popover-open')`), false,
    'hovering a tooltip-disabled heading must not open a layer');
  await page.send('Input.dispatchMouseEvent', {type:'mouseMoved',x:999,y:0});
  await page.send('Emulation.setDeviceMetricsOverride',{width:320,height:800,deviceScaleFactor:1,mobile:false});
  await checkCardGrid(1);
  await checkRecipes();
  const nowrapProbe = await page.evaluate(`(() => {
    const matrix = document.getElementById('heading-treatment-matrix');
    const heading = matrix.querySelector('[data-treatment="wrap-nowrap"]');
    const rect = matrix.getBoundingClientRect();
    return {wrap:getComputedStyle(heading).textWrap,
      overflows:heading.scrollWidth > heading.clientWidth,
      containment:getComputedStyle(matrix).overflowX,
      fits:rect.left >= 0 && rect.right <= document.documentElement.clientWidth};
  })()`);
  assert.deepEqual(nowrapProbe, {wrap:'nowrap', overflows:true, containment:'hidden', fits:true},
    'nowrap remains unwrapped but its probe does not widen the preview');
  const tokens = await page.evaluate(`['heading-token','heading-token-flex-child','heading-token-banner'].map(id => {
    const heading = document.getElementById(id);
    const style = getComputedStyle(heading);
    return {wrap:style.overflowWrap, clamp:style.webkitLineClamp,
      lines:heading.clientHeight / parseFloat(style.lineHeight),
      fits:heading.scrollWidth <= heading.clientWidth};
  })`);
  assert.deepEqual(tokens.map(token=>token.wrap), ['break-word', 'break-word', 'anywhere']);
  assert.ok(tokens.every(token=>token.lines > 1 && token.fits && token.clamp === 'none'),
    'long tokens wrap without clamping in flow, min-width:0 flex children and Banner');
  const flex = await page.evaluate(`(() => {
    const row = document.getElementById('heading-token-flex');
    const heading = document.getElementById('heading-token-flex-child');
    heading.style.minWidth = 'auto';
    const automatic = row.scrollWidth > row.clientWidth;
    heading.style.minWidth = '0';
    return {automatic, reset:row.scrollWidth <= row.clientWidth};
  })()`);
  assert.deepEqual(flex, {automatic:true, reset:true});
  const before = await page.evaluate(`document.querySelector('#heading-token').getBoundingClientRect().height`);
  await page.evaluate(`document.documentElement.style.fontSize='20px'`);
  assert.ok(await page.evaluate(`document.querySelector('#heading-token').getBoundingClientRect().height`)>before);
  assert.equal(await page.evaluate(`document.documentElement.scrollWidth<=320`),true);
  assert.deepEqual(page.errors,[]);assert.deepEqual(fixture.errors,[]);
  console.log('PASS Heading: source-derived patterns, levels/AX, logical alignment and tooltip placement, native events, reactive clamp, responsive grid, token wrapping and root scaling');
} finally {await page.close();await fixture.close();}
