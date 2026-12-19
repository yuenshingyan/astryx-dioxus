import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';

assert.ok(process.env.LAYER_HOST_URL, 'managed compiled hosting example is required');
const fixture = JSON.parse(await readFile(new URL('./fixtures/layer-host/source_unsafe.json', import.meta.url), 'utf8'));
const paths = ['../src/private_attributes/layer_root.js', '../src/private_attributes/layer_portal_boundary.js', '../src/layer/layer_host.js'];
const source = (await Promise.all(paths.map(path => readFile(new URL(path, import.meta.url), 'utf8')))).join('\n');
const install = `(() => { ${source}\nwindow.resolveHost=resolveLayerPortalTarget;
  window.markManaged=element=>Object.entries(rendererManagedRootProps).forEach(([name,value])=>element.setAttribute(name,value));
  window.markOwned=markLayerRoot; })()`;

await withTarget(async ({send,evaluate,waitFor,exceptions}) => {
  await evaluate(install);
  assert.equal(await evaluate('resolveHost(null)'), null);
  const unsafe = await evaluate(`(() => {
    const outcomes=[];
    for (const tag of ${JSON.stringify(fixture.unsafe_tags)}) {
      const root=document.createElement('section'), parent=document.createElement(tag), marker=document.createElement('template');
      document.body.append(root); root.append(parent); parent.append(marker);
      outcomes.push([tag,resolveHost(parent)===root]); root.remove();
    }
    return outcomes;
  })()`);
  assert.equal(unsafe.length, 61);
  assert.deepEqual(unsafe, fixture.unsafe_tags.map(tag=>[tag,true]), 'every pinned unsafe tag escapes to its parent');
  const boundaries = await evaluate(`(() => {
    const results=[];
    const check=(name,html,start,expected,managed=false,owned=false)=>{
      const root=document.createElement('section'); root.innerHTML=html; document.body.append(root);
      if(managed) markManaged(root.querySelector('#managed'));
      if(owned) markOwned(root.querySelector('#popup'));
      const actual=resolveHost(root.querySelector(start));
      results.push([name,actual===(expected==='root'?root:expected===null?null:root.querySelector(expected))]);
      root.remove();
    };
    check('safe inline','<div id="inline"><template></template></div>','#inline',null);
    check('safe wrapper under link','<a href="#x"><div id="inline"><template></template></div></a>','#inline','root');
    check('outermost unsafe','<p><em id="inline"><template></template></em></p>','#inline','root');
    check('managed correction','<div id="managed"><p id="inline"><template></template></p></div>','#inline','root',true);
    check('safe managed inline','<div id="managed"><div id="inline"><template></template></div></div>','#inline',null,true);
    check('noneditable not managed','<div contenteditable="false"><p id="inline"><template></template></p></div>','#inline','div');
    check('owned protects managed','<div id="managed"><div id="popup" popover="manual"><span id="inline"><template></template></span></div></div>','#inline','#popup',true,true);
    check('native popover alone not owned','<div id="managed"><div id="popup" popover="manual"><span id="inline"><template></template></span></div></div>','#inline','root',true,false);
    check('unsafe above owned','<a href="#x"><div id="popup"><span id="inline"><template></template></span></div></a>','#inline','root',false,true);
    check('unsafe resets owned before managed','<div id="managed"><a href="#x"><div id="popup"><span id="inline"><template></template></span></div></a></div>','#inline','root',true,true);
    check('dialog boundary','<table><tbody><tr><td><dialog id="dialog"><p id="inline"><template></template></p></dialog></td></tr></tbody></table>','#inline','#dialog');
    check('safe dialog position','<table><tbody><tr><td><dialog><div id="inline"><template></template></div></dialog></td></tr></tbody></table>','#inline',null);
    check('managed inside dialog','<dialog id="dialog"><div id="managed"><p id="inline"><template></template></p></div></dialog>','#inline','#dialog',true);
    check('nearest safe not body','<section><div id="safe"><p id="inline"><template></template></p></div></section>','#inline','#safe');
    check('outer structural ancestor beyond safe item','<section id="safe"><ul><li><p id="inline"><template></template></p></li></ul></section>','#inline','#safe');
    return results;
  })()`);
  assert.equal(boundaries.length, 15);
  assert.ok(boundaries.every(([,passed])=>passed), JSON.stringify(boundaries));
  const parsed = await evaluate(`(() => {
    const cases=[
      ['paragraph','<p id="before">before<template><div><a href="#x">rich</a></div></template>after</p><p id="after">next</p>'],
      ['table','<table><tbody><tr><template><div>rich</div></template></tr></tbody></table>'],
      ['list','<ul><template><div>rich</div></template></ul>'],
      ['select','<select><template><div>rich</div></template></select>'],
    ];
    return cases.map(([name,html])=>{
      const root=document.createElement('section'); root.innerHTML=html; document.body.append(root);
      const marker=root.querySelector('template');
      const target=resolveHost(marker.parentElement);
      const result={name,inert:!!marker.content.querySelector('div'),outsideRich:root.querySelector('div')===null,target:target===root,
        paragraph:name!=='paragraph'||root.querySelector('#before').textContent==='beforeafter'&&root.querySelector('#after').textContent==='next'};
      root.remove();return result;
    });
  })()`);
  assert.equal(parsed.length, 4);
  assert.ok(parsed.every(row=>row.inert&&row.outsideRich&&row.target&&row.paragraph),JSON.stringify(parsed));
  assert.equal(await evaluate(`(() => {
    const frame=document.createElement('iframe'); document.body.append(frame);
    const doc=frame.contentDocument; doc.body.innerHTML='<section id="safe"><div id="managed"><p id="inline"><template></template></p></div></section>';
    markManaged(doc.getElementById('managed'));
    const passed=resolveHost(doc.getElementById('inline'))===doc.getElementById('safe'); frame.remove();return passed;
  })()`),true,'resolver stays in the inline parent document');

  // Actual compiled Dioxus owner, inert markers, native surfaces and callbacks.
  await send('Page.navigate',{url:process.env.LAYER_HOST_URL});
  await waitFor(`document.querySelector('[data-host-trigger="phrasing"]')`);
  await evaluate(install);
  const card = name => `document.querySelector('.astryx-hover-card[aria-label=${JSON.stringify(name+' preview')} ]')`;
  const trigger = name => `document.querySelector('[data-host-trigger=${JSON.stringify(name)}]')`;
  const click = async expression => {
    const point = await evaluate(`(() => {const el=${expression}; el.scrollIntoView({block:'center'}); const r=el.getBoundingClientRect();return {x:r.x+r.width/2,y:r.y+r.height/2};})()`);
    for (const type of ['mousePressed','mouseReleased']) await send('Input.dispatchMouseEvent',{type,...point,button:'left',clickCount:1});
  };
  const key = async (key,code) => {
    for(const type of ['keyDown','keyUp']) await send('Input.dispatchKeyEvent',{type,key,code:key,windowsVirtualKeyCode:code});
  };
  const act = async name => {
    await click(trigger(name));
    await waitFor(`${card(name)}.matches(':popover-open')`);
    await click(`${card(name)}.querySelector('[data-host-action]')`);
    await waitFor(`${card(name)}.querySelector('output').textContent === '1'`);
  };
  await waitFor(`${card('safe')}?.parentElement.matches('[data-host-inline="safe"]')`);
  assert.equal(await evaluate(`${card('phrasing')}.parentElement.id`),'host-phrasing');
  assert.equal(await evaluate(`document.getElementById(${card('phrasing')}?.id+'-host')?.closest('p')?.dataset.hostUnsafe`),'phrasing');
  assert.equal(await evaluate(`${card('phrasing')}.parentElement.lastElementChild === ${card('phrasing')}`),true,'corrective surface enters the source-selected host');
  assert.equal(await evaluate(`getComputedStyle(${card('phrasing')}).getPropertyValue('--host-probe').trim()`),'retained');
  assert.equal(await evaluate(`${card('structural')}.parentElement.id`),'host-structural');
  assert.equal(await evaluate(`[...document.querySelector('ul[data-host-unsafe="structural"]').children].every(node=>node.tagName==='TEMPLATE')`),true);
  await act('phrasing');
  await evaluate(`${trigger('phrasing')}.focus()`);
  await key('Tab',9);
  assert.equal(await evaluate(`document.activeElement === ${card('phrasing')}.querySelector('[data-host-action]')`),true,'native invoker source keeps preview focus next to its trigger');
  await key('Escape',27);
  await waitFor(`!${card('phrasing')}.matches(':popover-open')`);

  await evaluate(`markManaged(document.getElementById('host-managed'))`);
  await click(`document.getElementById('host-managed-toggle')`);
  await waitFor(`${card('managed')}?.parentElement.id === 'host-managed-safe'`);
  await act('managed');
  assert.equal(await evaluate(`getComputedStyle(${card('managed')}).getPropertyValue('--host-probe').trim()`),'managed');
  await evaluate(`window.removedHostSurface=${card('managed')}`);
  // Owner disposal is an application operation, not a claim that a pointer
  // can reach a control covered by the native preview above it.
  await evaluate(`document.getElementById('host-managed-toggle').click()`);
  await waitFor(`!document.querySelector('[data-host-trigger="managed"]')`);
  await waitFor(`!removedHostSurface.isConnected`);
  assert.equal(await evaluate(`document.getElementById('host-managed').querySelector('template')`),null,'owner cleanup keeps foreign surface out of the managed tree');

  await evaluate(`markManaged(document.getElementById('host-owned-managed')); markOwned(document.getElementById('host-owned-popup'))`);
  await click(`document.getElementById('host-owned-toggle')`);
  await waitFor(`${card('owned')}?.parentElement.id === 'host-owned-popup'`);
  await act('owned');
  await evaluate(`document.getElementById('host-owned-toggle').click()`);
  await waitFor(`!document.querySelector('[data-host-trigger="owned"]')`);
  await waitFor(`!${card('owned')}`);

  await evaluate(`markManaged(document.getElementById('host-nested-managed'))`);
  await click(`document.getElementById('host-nested-toggle')`);
  await waitFor(`${card('nested-outer')} && ${card('nested-inner')}`);
  assert.equal(await evaluate(`${card('nested-outer')}.parentElement.matches('[data-host-inline="nested-outer"]')`),true,'safe outer preview stays inline in a managed root');
  assert.equal(await evaluate(`${card('nested-inner')}.parentElement === ${card('nested-outer')}`),true,'nested corrective preview stays in its real HoverCard owner');
  await click(trigger('nested-outer'));
  await waitFor(`${card('nested-outer')}.matches(':popover-open')`);
  await act('nested-inner');
  await new Promise(resolve=>setTimeout(resolve,100));
  assert.equal(await evaluate(`${card('nested-outer')}.matches(':popover-open') && ${card('nested-inner')}.matches(':popover-open')`),true,'pointer entry in the nested preview must not close its outer owner');
  await evaluate(`document.getElementById('host-nested-toggle').click()`);
  await waitFor(`!${card('nested-outer')} && !${card('nested-inner')}`);

  await click(`document.getElementById('host-modal-open')`);
  const modal = `document.querySelector('dialog[aria-label="Host modal"]')`;
  await waitFor(`${modal}.matches(':modal')`);
  await waitFor(`${card('modal')}.parentElement === ${modal}`);
  await act('modal');
  assert.equal(await evaluate(`${modal}.matches(':modal') && !${card('modal')}.closest('[inert]')`),true,'corrective hosting does not leave the native modal');
  await evaluate(`window.removedModalSurface=${card('modal')}`);
  await evaluate(`document.getElementById('host-modal-remove').click()`);
  await waitFor(`!document.querySelector('[data-host-trigger="modal"]')`);
  await waitFor(`!removedModalSurface.isConnected`);
  assert.equal(await evaluate(`${modal}.matches(':modal')`),true);
  await key('Escape',27);
  await waitFor(`!${modal}.open`);
  assert.deepEqual(exceptions,[]);
  console.log('Layer host: all61 source tags, ownership/dialog boundaries, inert parser cases, second document and compiled HoverCard placement/callback/focus/cleanup passed');
});
