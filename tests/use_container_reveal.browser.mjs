import assert from 'node:assert/strict';
import {pathToFileURL} from 'node:url';
import {withTarget} from './card_metrics.mjs';

export async function checkContainerRevealTemplate({send,evaluate,pause,waitFor}) {
  const root = '#container-reveal-template';
  await waitFor(`document.querySelector(${JSON.stringify(root)})`);
  const moveOutside = () => send('Input.dispatchMouseEvent',{type:'mouseMoved',x:0,y:0});
  const point = async selector => evaluate(`(() => { const e=document.querySelector(${JSON.stringify(selector)});e.scrollIntoView({block:'center',behavior:'instant'});const r=e.getBoundingClientRect();return {x:r.x+r.width/2,y:r.y+r.height/2}; })()`);
  const move = async selector => send('Input.dispatchMouseEvent',{type:'mouseMoved',...await point(selector)});
  const key = async (key,code=key) => {await send('Input.dispatchKeyEvent',{type:'keyDown',key,code});await send('Input.dispatchKeyEvent',{type:'keyUp',key,code});};
  const opacity = selector => `getComputedStyle(document.querySelector(${JSON.stringify(selector)})).opacity`;
  await send('Emulation.setFocusEmulationEnabled',{enabled:true});
  await send('Emulation.setEmulatedMedia',{features:[{name:'prefers-reduced-motion',value:'reduce'}]});
  await moveOutside();
  await evaluate('document.activeElement.blur()');
  assert.equal(await evaluate(`document.querySelector(${JSON.stringify(root+' h3')}).textContent`),'useContainerReveal — Reveal-on-hover Row Actions');
  for (const file of ['report.pdf','budget.xlsx','notes.txt']) {
    const row = `${root} [data-reveal-file="${file}"]`;
    const content = `${row} .astryx-container-reveal__content`;
    assert.equal(await evaluate(opacity(content)),'0');
    assert.equal(await evaluate(`document.querySelector(${JSON.stringify(row)}).querySelectorAll('button svg').length`),2,'both shared semantic glyphs render');
    await move(`${row} .astryx-item__content`);
    await waitFor(`${opacity(content)} === '1'`);
    const button = `${row} button[aria-label="Delete ${file}"]`;
    const p = await point(button);
    await send('Input.dispatchMouseEvent',{type:'mouseMoved',...p});
    await send('Input.dispatchMouseEvent',{type:'mousePressed',button:'left',clickCount:1,...p});
    await send('Input.dispatchMouseEvent',{type:'mouseReleased',button:'left',clickCount:1,...p});
    await waitFor(`document.querySelector('#container-reveal-action').textContent === ${JSON.stringify('Delete '+file)}`);
    await evaluate('document.activeElement.blur()');
    await moveOutside();
    await waitFor(`${opacity(content)} === '0'`);
  }
  const ax=await send('Accessibility.getFullAXTree');
  for(const file of ['report.pdf','budget.xlsx','notes.txt']) for(const verb of ['Edit','Delete'])
    assert.ok(ax.nodes.some(n=>!n.ignored && n.role?.value==='button' && n.name?.value===`${verb} ${file}`),`${verb} ${file} remains in AX while visually hidden`);
  await evaluate(`(() => { const b=document.createElement('button');b.id='reveal-tab-anchor';b.textContent='Keyboard test anchor';const root=document.querySelector('${root}');root.insertBefore(b,root.firstChild);b.focus(); })()`);
  await key('Tab');
  await waitFor(`document.activeElement.getAttribute('aria-label') === 'Edit report.pdf'`);
  await waitFor(`${opacity(`${root} [data-reveal-file="report.pdf"] .astryx-container-reveal__content`)} === '1'`);
  await key(' ','Space');
  await waitFor(`document.querySelector('#container-reveal-action').textContent === 'Edit report.pdf'`);
  await evaluate(`document.getElementById('reveal-tab-anchor').remove();document.activeElement.blur()`);
  await moveOutside();
  await pause(20);
  console.log('useContainerReveal: named rows, six AX names, native mouse commands, hidden-to-Tab reveal and native Space passed');
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  assert.ok(process.env.SHOWCASE_URL,'SHOWCASE_URL is required');
  await withTarget(async target => {
    console.log('useContainerReveal engine:',target.browser.Browser);
    await target.send('Page.navigate',{url:process.env.SHOWCASE_URL});
    await checkContainerRevealTemplate(target);
    assert.deepEqual(target.exceptions,[]);
  });
}
