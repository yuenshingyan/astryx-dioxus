import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';
import {sourceIconXml,svgTreeFunction} from './fixtures/row-status/source-icons.mjs';
import {heroiconTrees} from './fixtures/use-icon/artwork.mjs';

assert.ok(process.env.USE_ICON_URL,'USE_ICON_URL is required');
await withTarget(async t=>{
 const {send,evaluate,waitFor}=t;
 await send('Page.addScriptToEvaluateOnNewDocument',{source:`(()=>{const Native=MutationObserver;const active=new Set();window.__iconObservers={created:0,disconnected:0,active:0};window.MutationObserver=class extends Native{observe(target,options){if(target===document.documentElement&&options.attributeFilter?.length===1&&options.attributeFilter[0]==='data-astryx-theme'&&!active.has(this)){active.add(this);window.__iconObservers.created++;window.__iconObservers.active=active.size;}return super.observe(target,options);}disconnect(){if(active.delete(this)){window.__iconObservers.disconnected++;window.__iconObservers.active=active.size;}return super.disconnect();}};})()`});
 await send('Page.navigate',{url:process.env.USE_ICON_URL});await send('Page.bringToFront');await send('Emulation.setFocusEmulationEnabled',{enabled:true});
 await waitFor("document.querySelector('#icon-provider-success > svg')!==null");
 console.log('useIcon lifecycle engine:',t.browser.Browser);
 const store=`document.documentElement[Symbol.for('astryx.dioxus.rootThemeName')]`;
 const count=()=>evaluate(`${store}?.listeners.size??0`);
 const raf=()=>evaluate('new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))');
 const click=async id=>{
  await evaluate(`document.getElementById(${JSON.stringify(id)}).scrollIntoView({block:'center',behavior:'instant'})`);await raf();
  const p=await evaluate(`(()=>{const e=document.getElementById(${JSON.stringify(id)});window.__iconExpected=e;window.__iconClicked=null;document.addEventListener('click',v=>window.__iconClicked={trusted:v.isTrusted,matches:v.composedPath().includes(window.__iconExpected)},{once:true,capture:true});const b=e.getBoundingClientRect();return{x:b.x+b.width/2,y:b.y+b.height/2};})()`);
  await send('Input.dispatchMouseEvent',{type:'mouseMoved',...p});await send('Input.dispatchMouseEvent',{type:'mousePressed',button:'left',clickCount:1,...p});await send('Input.dispatchMouseEvent',{type:'mouseReleased',button:'left',clickCount:1,...p});await raf();
  assert.deepEqual(await evaluate('window.__iconClicked'),{trusted:true,matches:true});
 };
 const glyph=id=>`document.querySelector('#${id} > svg')`;
 const registry=id=>evaluate(`${glyph(id)}?.dataset.registry??null`);
 const provider=async()=>{
  assert.equal(await registry('icon-provider-success'),'provider');assert.equal(await registry('icon-provider-fallback'),'global');
  assert.equal(await evaluate(`${glyph('icon-provider-success')}.dataset.requestSize`),'md');
  assert.equal(await evaluate("document.querySelector('[aria-label=\"Provider success\"] svg').dataset.requestSize"),'sm');
 };
 await provider();assert.equal(await count(),0);assert.deepEqual(await evaluate('window.__iconObservers'),{created:0,disconnected:0,active:0});
 // Both exact trees and original default vocabulary; this does not execute React paint.
 const expected=await evaluate(`(()=>{const tree=${svgTreeFunction};return Object.fromEntries(Object.entries(${JSON.stringify(sourceIconXml)}).map(([name,xml])=>{const doc=new DOMParser().parseFromString(xml,'image/svg+xml');if(doc.querySelector('parsererror'))throw new Error(name);return[name,tree(doc.documentElement)];}));})()`);
 const defaults=await evaluate(`(()=>{const tree=${svgTreeFunction};return Object.fromEntries(Array.from(document.querySelectorAll('#icon-default-glyphs [data-glyph-name]'),e=>[e.dataset.glyphName,tree(e.querySelector(':scope > svg'))]));})()`);
 assert.equal(Object.keys(defaults).length,29);for(const [name,tree] of Object.entries(defaults))assert.deepEqual(tree,expected[name],name);
 await click('icon-root-a');await click('icon-readers');await waitFor(`${store}?.listeners.size===6&&${glyph('icon-root-success')}?.dataset.registry==='a'`);
 assert.deepEqual(await evaluate('window.__iconObservers'),{created:1,disconnected:0,active:1});
 assert.equal(await registry('icon-root-extension'),'a');assert.equal(await registry('icon-root-empty'),null);assert.equal(await registry('icon-root-conditional'),null);
 assert.equal(await evaluate("document.getElementById('icon-root-empty').children.length"),0,'empty theme result is terminal, not global fallback');
 assert.deepEqual(await evaluate(`(()=>{const e=${glyph('icon-root-success')},b=e.getBoundingClientRect();return[e.parentElement.children.length,e.parentElement.firstElementChild===e,b.width,b.height,getComputedStyle(e.querySelector('path')).fill,e.dataset.requestSize,e.getAttribute('data-request-variant')];})()`),[1,true,18,18,'rgb(12, 34, 56)','md',null]);
 assert.deepEqual(await evaluate("(()=>{const e=document.querySelector('[aria-label=\"Root success\"] svg'),b=e.getBoundingClientRect();return[e.dataset.requestSize,b.width,b.height];})()"),['lg',24,24]);
 await click('icon-root-b');await waitFor(`${glyph('icon-root-success')}?.dataset.registry==='b'&&${glyph('icon-root-conditional')}?.dataset.registry==='b'`);await provider();assert.equal(await count(),6);
 for(const id of ['icon-root-unknown','icon-root-empty','icon-root-missing']){
  await click(id);await waitFor(`${glyph('icon-root-extension')}?.dataset.registry==='global'&&${glyph('icon-root-success')}?.dataset.registry===undefined`);
  assert.equal(await registry('icon-root-empty'),'global');assert.equal(await registry('icon-root-conditional'),null);await provider();
  const actual=await evaluate(`(()=>{const tree=${svgTreeFunction};return tree(${glyph('icon-root-success')});})()`);assert.deepEqual(actual,expected.success);
 }
 await click('icon-root-a');await waitFor(`${glyph('icon-root-success')}?.dataset.registry==='a'`);
 await evaluate(`window.__stableRaw=${glyph('icon-root-success')}`);
 await click('icon-replace-root');await waitFor(`${glyph('icon-root-success')}?.dataset.registry==='a-replaced'`);await provider();assert.equal(await evaluate("document.querySelector('[aria-label=\"Root success\"] svg').dataset.registry"),'a-replaced');assert.equal(await evaluate(`${glyph('icon-root-success')}===window.__stableRaw`),true);assert.deepEqual(await evaluate('window.__iconObservers'),{created:1,disconnected:0,active:1});
 await click('icon-switch-kind');await waitFor(`${store}?.listeners.size===7&&document.querySelector('#icon-kind-switch svg')?.dataset.registry==='a-replaced'`);
 await click('icon-switch-kind');await waitFor(`${store}?.listeners.size===6&&document.querySelector('#icon-kind-switch svg')?.dataset.direct==='true'`);
 await click('icon-root-b');await waitFor(`${glyph('icon-root-success')}?.dataset.registry==='b'`);assert.equal(await evaluate("document.querySelector('#icon-kind-switch svg').dataset.direct"),'true');
 await click('icon-provider-callback');assert.equal(await evaluate("document.querySelector('#icon-callback-slot > svg').dataset.registry"),'provider');assert.equal(await count(),6);
 await click('icon-callback');await waitFor(`${store}?.listeners.size===7&&document.querySelector('#icon-callback-slot > svg')?.dataset.registry==='b'`);
 await click('icon-callback-clear');await waitFor(`${store}?.listeners.size===6&&document.querySelector('#icon-callback-slot > svg')===null`);
 await evaluate(`window.__removedRaw=${glyph('icon-root-success')}`);await click('icon-readers');await waitFor(`${store}===undefined`);assert.equal(await evaluate('window.__removedRaw.isConnected'),false);assert.deepEqual(await evaluate('window.__iconObservers'),{created:1,disconnected:1,active:0});await provider();
 await click('icon-root-a');assert.equal(await count(),0);await click('icon-readers');await waitFor(`${store}?.listeners.size===6&&${glyph('icon-root-success')}?.dataset.registry==='a-replaced'`);assert.deepEqual(await evaluate('window.__iconObservers'),{created:2,disconnected:1,active:1});
 // Queue mutations and disable/unmount without animation-frame waits between input events.
 const burstPoints=await evaluate(`Object.fromEntries(['icon-readers','icon-switch-kind','icon-root-a','icon-root-b'].map(id=>{const b=document.getElementById(id).getBoundingClientRect();return[id,{x:b.x+b.width/2,y:b.y+b.height/2}];}))`);
 for(const id of ['icon-readers','icon-switch-kind','icon-root-a','icon-switch-kind','icon-root-b'])for(const type of ['mousePressed','mouseReleased'])await send('Input.dispatchMouseEvent',{type,button:'left',clickCount:1,...burstPoints[id]});
 await waitFor(`${store}===undefined&&document.querySelector('#icon-root-readers')===null&&document.querySelector('#icon-kind-switch svg')?.dataset.direct==='true'`);assert.equal(await evaluate('window.__iconObservers.active'),0);
 await click('icon-readers');await waitFor(`${store}?.listeners.size===6&&${glyph('icon-root-success')}?.dataset.registry==='b'`);await click('icon-readers');await waitFor(`${store}===undefined`);assert.equal(await evaluate('window.__iconObservers.active'),0);
 // Actual source Status Row recipe, not the prior raw-glyph sample or guessed aliases.
 await click('icon-root-missing');await click('icon-recipe');await waitFor("document.querySelectorAll('#use-icon-overridden-theme svg').length===3");
 assert.equal(await evaluate("document.querySelector('#use-icon-hook-usage h3').textContent"),'useIcon — Status Row');
 for(const id of ['use-icon-current-theme','use-icon-overridden-theme']){
  assert.deepEqual(await evaluate(`Array.from(document.querySelectorAll('#${id} .astryx-stack--horizontal .astryx-text'),e=>e.textContent)`),['Passed','Flaky','Failed']);
  assert.equal(await evaluate(`document.getElementById('${id}').querySelectorAll('svg[aria-hidden="true"]').length`),3);
 }
 const actualHero=await evaluate(`(()=>{const tree=${svgTreeFunction};return Array.from(document.querySelectorAll('#use-icon-overridden-theme svg'),e=>tree(e));})()`);assert.deepEqual(actualHero,heroiconTrees);
 await waitFor(`${store}?.listeners.size===3`);
 await evaluate("document.getElementById('use-icon-overridden-theme').style.cssText='font-size:20px;color:rgb(90,20,12)'");
 assert.deepEqual(await evaluate("Array.from(document.querySelectorAll('#use-icon-overridden-theme svg'),e=>{const b=e.getBoundingClientRect();return[b.width,b.height,getComputedStyle(e.querySelector('path')).fill];})"),Array(3).fill([20,20,'rgb(90, 20, 12)']));
 const {nodes}=await send('Accessibility.getFullAXTree');const byId=new Map(nodes.map(n=>[n.nodeId,n]));const group=nodes.find(n=>!n.ignored&&n.role?.value==='group'&&n.name?.value==='Source Status Row recipe');assert.ok(group);
 const descend=n=>(n.childIds??[]).flatMap(id=>{const child=byId.get(id);return child?[child,...descend(child)]:[];});const scoped=descend(group).filter(n=>!n.ignored);
 for(const label of ['Passed','Flaky','Failed'])assert.equal(scoped.filter(n=>n.role?.value==='StaticText'&&n.name?.value===label).length,2,label+' scoped AX text');
 assert.equal(scoped.filter(n=>n.role?.value==='image').length,0);
 assert.equal(await evaluate("document.querySelectorAll('#use-icon-hook-usage [role=img]').length"),0,'raw decorative SVGs do not add accessible image names');
 await evaluate("window.__oldHero=document.querySelector('#use-icon-overridden-theme svg')");await click('icon-recipe');await waitFor(`${store}===undefined`);assert.equal(await evaluate('window.__oldHero.isConnected'),false);
 assert.deepEqual(t.exceptions,[]);
 console.log('useIcon: exact 29 defaults/three real Heroicons, root/provider/global/default precedence, namespace/empty cases, stable caller refresh, named/direct/callback transitions, shared observer cleanup/remount and source Status Row passed');
});
