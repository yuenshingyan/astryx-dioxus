import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';
import {checkTablePagination} from './use_table_pagination.browser.mjs';

assert.ok(process.env.TABLE_PAGINATION_URL,'TABLE_PAGINATION_URL is required');
await withTarget(async t=>{
 const {send,evaluate,waitFor}=t;
 console.log('useTablePagination lifecycle engine:',t.browser.Browser);
 await send('Page.navigate',{url:process.env.TABLE_PAGINATION_URL});
 await checkTablePagination(t);
 const root=`document.getElementById('table-pagination-live')`;
 await waitFor(`${root}?.querySelectorAll('nav').length===2`);
 const raf=()=>evaluate('new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))');
 const names=()=>evaluate(`Array.from(${root}.querySelectorAll('nav'),n=>n.getAttribute('aria-label'))`);
 const nav=()=>`${root}.querySelector('nav')`;
 const count=()=>evaluate(`${root}.querySelectorAll('nav').length`);
 const wrappers=()=>evaluate(`${root}.querySelectorAll('.astryx-table-pagination').length`);
 const state=()=>evaluate(`${root}.querySelector('[data-pagination-state]').textContent`);
 const key=async(key,code=key,text)=>{const windowsVirtualKeyCode={End:35,Enter:13,ArrowDown:40,' ':32,'1':49}[key];await send('Input.dispatchKeyEvent',{type:text?'keyDown':'rawKeyDown',key,code,nativeVirtualKeyCode:windowsVirtualKeyCode,windowsVirtualKeyCode,...(text?{text}: {})});await send('Input.dispatchKeyEvent',{type:'keyUp',key,code,nativeVirtualKeyCode:windowsVirtualKeyCode,windowsVirtualKeyCode});};
 const click=async expression=>{
  await evaluate(`(${expression}).scrollIntoView({block:'center',behavior:'instant'})`);await raf();
  const p=await evaluate(`(()=>{const n=${expression};window.__liveExpected=n;window.__liveClick=null;document.addEventListener('click',e=>window.__liveClick={matches:e.composedPath().includes(window.__liveExpected),trusted:e.isTrusted},{once:true,capture:true});const r=n.getBoundingClientRect();return{x:r.x+r.width/2,y:r.y+r.height/2};})()`);
  await send('Input.dispatchMouseEvent',{type:'mouseMoved',...p});await send('Input.dispatchMouseEvent',{type:'mousePressed',button:'left',clickCount:1,...p});await send('Input.dispatchMouseEvent',{type:'mouseReleased',button:'left',clickCount:1,...p});await raf();
  assert.deepEqual(await evaluate('window.__liveClick'),{matches:true,trusted:true});
 };
 const knob=async name=>{await click(`document.getElementById('pagination-live-${name}')`);};
 const rows=async()=>{
  assert.equal(await evaluate(`${root}.querySelector('table').tBodies[0].rows.length`),13);
  assert.equal(await evaluate(`${root}.querySelector('table').tBodies[0].rows[0].textContent`),'Live row 1');
  assert.equal(await evaluate(`${root}.querySelector('table').tBodies[0].rows[12].textContent`),'Live row 13');
  assert.equal(await evaluate(`${root}.querySelector('[data-plugin-stable]').dataset.pluginStable`),'true');
 };
 const placement=async sides=>{
  const actual=await evaluate(`(()=>{const v=${root}.querySelector('.astryx-table-scroll-wrapper');return Array.from(${root}.querySelectorAll('.astryx-table-pagination'),w=>({side:w.dataset.position,inViewport:v.contains(w),adjacent:w.dataset.position==='above'?w.nextElementSibling===v:w.previousElementSibling===v,margin:parseFloat(getComputedStyle(w)[w.dataset.position==='above'?'marginBottom':'marginTop']),token:parseFloat(getComputedStyle(w).getPropertyValue('--spacing-2'))*parseFloat(getComputedStyle(document.documentElement).fontSize)}));})()`);
  assert.deepEqual(actual.map(x=>x.side),sides);
  for(const x of actual){assert.equal(x.inViewport,false);assert.equal(x.adjacent,true);assert.equal(x.margin,x.token);}
 };
 await rows();await placement(['above','below']);assert.deepEqual(await names(),['Table pagination (top)','Table pagination (bottom)']);
 for(const [name,sides] of [['above',['above']],['below',['below']],['both',['above','below']],['none',[]]]) {await knob(name);await placement(sides);await rows();}
 assert.equal(await count(),0);await knob('both');
 await knob('label');assert.deepEqual(await names(),['Inventory pages (top)','Inventory pages (bottom)']);
 await knob('label-default');await knob('language');await waitFor(`${nav()}.getAttribute('aria-label')==='Pages du tableau — haut'`);assert.deepEqual(await names(),['Pages du tableau — haut','Pages du tableau — bas']);
 await knob('label');assert.deepEqual(await names(),['Inventory pages — haut','Inventory pages — bas']);
 await knob('language');await knob('label-default');
 for(const [name,value,computed] of [['start','flex-start','flow-start'],['center','center','center'],['end','flex-end','flow-end']]) {
  await knob(name);assert.equal(await evaluate(`${nav()}.parentElement.style.justifyContent`),value);assert.equal(await evaluate(`getComputedStyle(${nav()}.parentElement).justifyContent`),computed);await rows();
 }
 for(const [name,size] of [['sm','sm'],['md','md']]){await knob(name);assert.deepEqual(await evaluate(`Array.from(${root}.querySelectorAll('nav'),n=>n.dataset.size)`),[size,size]);}
 await knob('items');
 for(const name of ['pages','count','compact','dots','arrows']){
  await knob(name);
  if(name==='dots')assert.equal(await evaluate(`${nav()}.querySelectorAll('[role="radio"]').length`),5);
  if(name==='arrows')assert.equal(await evaluate(`${nav()}.querySelectorAll('.astryx-pagination__controls button').length`),2);
  if(name==='count')assert.match(await evaluate(`${nav()}.textContent`),/11–20 of 45/);
  await rows();
 }
 await knob('pages');await knob('six');await knob('callback');
 await click(`${nav()}.querySelector('[aria-label="Go to page 4"]')`);
 await waitFor(`${root}.querySelector('[data-pagination-state]').textContent==='4:10'`);
 assert.ok((await evaluate(`${root}.querySelector('[data-pagination-requests]').textContent`)).endsWith('1:page:4'),'callback uses its new captured generation');
 // Native selection is distinct from the simulated transport in the recovered suite.
 const select=`${nav()}.querySelector('select')`;
 await evaluate(`(()=>{const p=document.createElement('select');p.id='independent-native-select';p.style.cssText='position:fixed;top:0;left:0;z-index:100000';p.innerHTML='<option value="7">7</option><option value="10" selected>10</option><option value="11">11</option>';document.body.append(p);window.__independentSelectEvents=[];for(const type of ['keydown','keyup','input','change'])p.addEventListener(type,e=>queueMicrotask(()=>window.__independentSelectEvents.push({type,key:e.key,keyCode:e.keyCode,prevented:e.defaultPrevented,trusted:e.isTrusted,value:p.value})));p.focus();})()`);
 await key('1','Digit1','1');
 assert.equal(await evaluate("document.getElementById('independent-native-select').value"),'11');
 assert.deepEqual(await evaluate("window.__independentSelectEvents.filter(e=>e.type==='input'||e.type==='change').map(e=>({type:e.type,trusted:e.trusted,prevented:e.prevented,value:e.value}))"),[{type:'input',trusted:true,prevented:false,value:'11'},{type:'change',trusted:true,prevented:false,value:'11'}]);
 console.log('independent native selector: trusted typeahead/input/change selected 11');
 await evaluate("document.getElementById('independent-native-select').remove()");
 await evaluate(`window.__liveKeyEvents=[];for(const type of ['keydown','keyup','input','change'])(${select}).addEventListener(type,e=>queueMicrotask(()=>window.__liveKeyEvents.push({type,key:e.key,keyCode:e.keyCode,prevented:e.defaultPrevented,trusted:e.isTrusted,value:e.target.value})));window.__liveSizeEvent=null;(${select}).addEventListener('change',e=>window.__liveSizeEvent={trusted:e.isTrusted,value:e.target.value},{once:true});(${select}).focus()`);
 await key('1','Digit1','1');
 assert.equal(await evaluate(`document.activeElement===(${select})`),true);
 assert.deepEqual(await evaluate("window.__liveKeyEvents.filter(e=>e.type==='input'||e.type==='change').map(e=>({type:e.type,trusted:e.trusted,prevented:e.prevented,value:e.value}))"),[{type:'input',trusted:true,prevented:false,value:'11'},{type:'change',trusted:true,prevented:false,value:'11'}]);
 await waitFor(`${root}.querySelector('[data-pagination-state]').textContent==='1:11'`);
 assert.deepEqual(await evaluate('window.__liveSizeEvent'),{trusted:true,value:'11'});
 assert.ok((await evaluate(`${root}.querySelector('[data-pagination-requests]').textContent`)).endsWith('1:size:11,1:page:1'));
 assert.deepEqual(await evaluate(`Array.from(${root}.querySelectorAll('select'),s=>s.value)`),['11','11']);
 await rows();await knob('replace-callback');await click(`${nav()}.querySelector('[aria-label="Go to page 3"]')`);
 await waitFor(`${root}.querySelector('[data-pagination-state]').textContent==='3:11'`);
 assert.ok((await evaluate(`${root}.querySelector('[data-pagination-requests]').textContent`)).endsWith('replacement:1:page:3'),'different callback handle replaces the old handle without another config change');
 await knob('defer');await click(`${nav()}.querySelector('[aria-label="Go to page 4"]')`);
 assert.equal(await state(),'3:11');assert.deepEqual(await evaluate(`Array.from(${root}.querySelectorAll('[aria-current="page"]'),e=>e.textContent.trim())`),['3','3']);
 assert.ok((await evaluate(`${root}.querySelector('[data-pagination-requests]').textContent`)).endsWith('replacement:1:page:4'));
 // Explicitly simulated change tests refusal/rollback, not native picker input.
 await evaluate(`(()=>{const s=${select};s.value='7';s.dispatchEvent(new Event('change',{bubbles:true}));})()`);await raf();
 assert.equal(await state(),'3:11');assert.deepEqual(await evaluate(`Array.from(${root}.querySelectorAll('select'),s=>s.value)`),['11','11']);
 assert.ok((await evaluate(`${root}.querySelector('[data-pagination-requests]').textContent`)).endsWith('replacement:1:size:7,replacement:1:page:1'));
 await knob('commit');await waitFor(`${root}.querySelector('[data-pagination-state]').textContent==='1:7'`);await rows();
 await knob('items');await knob('size-ten');await knob('page-zero');
 assert.equal(await state(),'0:10','hook does not mutate caller state');assert.equal(await evaluate(`${nav()}.querySelector('[aria-current="page"]').textContent.trim()`),'1');
 await knob('size-nan');assert.equal(await evaluate(`${nav()}.querySelector('select').value`),'10');
 await knob('size-zero');assert.equal(await evaluate(`${nav()}.querySelector('[aria-label="Go to page 45"]')!==null`),true,'zero normalizes to one item per page');
 await knob('size-fraction');assert.equal(await evaluate(`${nav()}.querySelector('select').value`),'7');assert.equal(await evaluate(`${nav()}.querySelector('[aria-label="Go to page 7"]')!==null`),true);await knob('size-ten');
 await knob('zero');assert.equal(await count(),0);assert.equal(await wrappers(),2,'upstream zero-total transform retains empty wrappers');await rows();
 await knob('one');assert.equal(await count(),0);assert.equal(await wrappers(),0,'single-page transform returns children unchanged');await rows();
 await knob('cursor-more');assert.equal(await count(),2);assert.equal(await evaluate(`${nav()}.querySelectorAll('.astryx-pagination__controls button').length`),2);
 assert.equal(await evaluate(`${nav()}.querySelector('[aria-label="Next page"]').getAttribute('aria-disabled')`),null);
 await click(`${nav()}.querySelector('[aria-label="Next page"]')`);await waitFor(`${root}.querySelector('[data-pagination-state]').textContent==='2:10'`);
 await knob('cursor-end');assert.equal(await evaluate(`${nav()}.querySelector('[aria-label="Next page"]').getAttribute('aria-disabled')`),'true');
 const before=await evaluate(`${root}.querySelector('[data-pagination-requests]').textContent`);
 await click(`${nav()}.querySelector('[aria-label="Next page"]')`);assert.equal(await evaluate(`${root}.querySelector('[data-pagination-requests]').textContent`),before);await rows();
 await knob('six');
 await evaluate(`window.__oldPaginationNav=${nav()}`);await knob('toggle');await waitFor(`${root}.querySelectorAll('nav').length===0`);assert.equal(await evaluate('window.__oldPaginationNav.isConnected'),false);await rows();
 await knob('toggle');await waitFor(`${root}.querySelectorAll('nav').length===2`);assert.equal(await evaluate(`window.__oldPaginationNav===${nav()}`),false);await rows();
 await evaluate(`window.__removedOwnerNav=${nav()}`);await click("document.getElementById('pagination-owner-toggle')");
 await waitFor(`${root}===null`);assert.equal(await evaluate('window.__removedOwnerNav.isConnected'),false);
 await click("document.getElementById('pagination-owner-toggle')");await waitFor(`${root}?.querySelectorAll('nav').length===2`);
 assert.equal(await state(),'2:10');assert.equal(await evaluate(`${root}.querySelector('[data-pagination-requests]').textContent`),'');await rows();
 assert.equal(await evaluate(`window.__removedOwnerNav===${nav()}`),false);
 assert.deepEqual(t.exceptions,[]);
 console.log('useTablePagination: live slot/options, stable identity, localization/totals, native selector ordering, new captures/replaced handles, refused/deferred commits, untouched rows and actual hook-owner disposal/remount passed');
});
