import assert from 'node:assert/strict';
import {pathToFileURL} from 'node:url';
import {withTarget} from './card_metrics.mjs';

export async function checkTablePagination(t) {
  const {send,evaluate,waitFor,exceptions}=t;
  await send('Page.bringToFront');
  await send('Emulation.setFocusEmulationEnabled',{enabled:true});
  await waitFor("document.querySelector('#table-pagination-default nav')!==null");
  const section = name => `document.querySelector('#table-pagination-${name}')`;
  const nav = (name,label) => `${section(name)}?.querySelector('nav[aria-label="${label}"]')`;
  const table = name => `${section(name)}?.querySelector('table')`;
  const button=(landmark,label)=>`${landmark}.querySelector('button[aria-label="${label}"]')`;
  const current=landmark=>`${landmark}?.querySelector('[aria-current="page"]')?.textContent.trim()`;
  const firstUser=name=>`${table(name)}?.tBodies[0].rows[0].cells[0].textContent.trim()`;
  const key=async(key,code=key,text)=>{await send('Input.dispatchKeyEvent',{type:'keyDown',key,code,...(text?{text}: {})});await send('Input.dispatchKeyEvent',{type:'keyUp',key,code});};
  // Independent CSSOM probe: retain exact authored values and exact geometry,
  // rather than widening a comparison to accept arbitrary computed strings.
  const cssom=await evaluate(`(()=>{const p=document.createElement('div'),c=document.createElement('div');p.style.cssText='all:initial;display:flex;width:120px;height:20px;justify-content:flex-start';c.style.cssText='all:initial;display:block;width:20px;height:20px;flex:none';p.append(c);document.body.append(p);const start={authored:p.style.justifyContent,computed:getComputedStyle(p).justifyContent,left:c.getBoundingClientRect().left-p.getBoundingClientRect().left};p.style.justifyContent='flex-end';const end={authored:p.style.justifyContent,computed:getComputedStyle(p).justifyContent,left:c.getBoundingClientRect().left-p.getBoundingClientRect().left};p.remove();return{start,end};})()`);
  assert.deepEqual(cssom,{start:{authored:'flex-start',computed:'flow-start',left:0},end:{authored:'flex-end',computed:'flow-end',left:100}});
  console.log('independent native CSSOM/geometry probe',cssom);
  const click=async expression=>{
    await evaluate(`(${expression}).scrollIntoView({block:'center',behavior:'instant'})`);
    await evaluate('new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))');
    const p=await evaluate(`(()=>{const b=(${expression}).getBoundingClientRect();window.__paginationExpected=${expression};window.__paginationClick=null;document.addEventListener('click',e=>window.__paginationClick={matches:e.composedPath().includes(window.__paginationExpected),trusted:e.isTrusted},{once:true,capture:true});return{x:b.x+b.width/2,y:b.y+b.height/2};})()`);
    await send('Input.dispatchMouseEvent',{type:'mouseMoved',...p});
    await send('Input.dispatchMouseEvent',{type:'mousePressed',button:'left',clickCount:1,...p});
    await send('Input.dispatchMouseEvent',{type:'mouseReleased',button:'left',clickCount:1,...p});
    assert.deepEqual(await evaluate('window.__paginationClick'),{matches:true,trusted:true});
  };
  // Explicit simulated selector transport, separate from native keyboard selection below.
  const choose=(select,value)=>evaluate(`(()=>{const e=${select};e.value=${JSON.stringify(String(value))};e.dispatchEvent(new Event('change',{bubbles:true}));})()`);
  const axName=async(selector,label)=>{
    const {root}=await send('DOM.getDocument');const {nodeId}=await send('DOM.querySelector',{nodeId:root.nodeId,selector});assert.ok(nodeId);
    const {nodes}=await send('Accessibility.getPartialAXTree',{nodeId,fetchRelatives:false});
    assert.ok(nodes.some(n=>!n.ignored&&n.role?.value==='navigation'&&n.name?.value===label),label+' scoped AX landmark');
  };
  const defaults=nav('default','Table pagination');await waitFor(`${current(defaults)}==='1'`);
  assert.equal(await evaluate(`${table('default')}.tBodies[0].rows.length`),10);
  assert.equal(await evaluate(`${defaults}.querySelector('select')`),null);
  assert.ok(await evaluate(`(()=>{const n=${defaults},v=${table('default')}.closest('.astryx-table-scroll-wrapper');return n.parentElement.previousElementSibling===v&&getComputedStyle(n.parentElement).justifyContent==='center'&&parseFloat(getComputedStyle(n.parentElement).marginTop)>0&&!v.contains(n);})()`));
  const top=nav('both','Both user pages (top)'),bottom=nav('both','Both user pages (bottom)');
  assert.ok(await evaluate(`(()=>{const v=${table('both')}.closest('.astryx-table-scroll-wrapper');return ${top}.parentElement.nextElementSibling===v&&${bottom}.parentElement.previousElementSibling===v&&parseFloat(getComputedStyle(${top}.parentElement).marginBottom)>0;})()`));
  for(const side of ['top','bottom']) await axName(`#table-pagination-both nav[aria-label="Both user pages (${side})"]`,`Both user pages (${side})`);
  const pageTwo=button(top,'Go to page 2');await evaluate(`${pageTwo}.focus()`);await key('Enter','Enter','\r');
  await waitFor(`${current(top)}==='2'&&${current(bottom)}==='2'&&${firstUser('both')}==='User 11'`);
  assert.equal(await evaluate(`document.activeElement===${pageTwo}`),true);
  await click(button(bottom,'Go to page 3'));await waitFor(`${current(top)}==='3'&&${firstUser('both')}==='User 21'`);
  const sized=nav('page-size','Sized user pages');await click(button(sized,'Next page'));await waitFor(`${firstUser('page-size')}==='User 11'`);
  assert.equal(await evaluate(`${sized}.querySelector('select').value`),'10');await choose(`${sized}.querySelector('select')`,25);
  await waitFor(`${sized}.querySelector('select').value==='25'&&${current(sized)}==='1'&&${table('page-size')}.tBodies[0].rows.length===25`);
  assert.equal(await evaluate(firstUser('page-size')),'User 1');assert.equal(await evaluate(`${button(sized,'Go to page 3')}`),null);
  const cursor=nav('cursor','Cursor user pages'),next=button(cursor,'Next page'),previous=button(cursor,'Previous page');
  assert.equal(await evaluate(`${previous}.getAttribute('aria-disabled')`),'true');assert.equal(await evaluate(`${cursor}.querySelectorAll('button').length`),2);
  for(const user of [11,21,31,41]) {await click(next);await waitFor(`${firstUser('cursor')}==='User ${user}'`);}
  await waitFor(`${next}.getAttribute('aria-disabled')==='true'`);await click(previous);await waitFor(`${firstUser('cursor')}==='User 31'&&${next}.getAttribute('aria-disabled')!=='true'`);
  const server=nav('server','Server-side pages');await click(button(server,'Go to page 5'));await waitFor(`${current(server)}==='5'&&${firstUser('server')}==='User 41'`);
  const selectable=nav('selection','Selectable user pages'),userOne=`${table('selection')}.querySelector('input[aria-label="Select User 1"]')`;
  await click(userOne);await waitFor(`${section('selection')}.querySelector('p').textContent==='Selected: 1'`);
  await click(button(selectable,'Next page'));await waitFor(`${current(selectable)}==='2'&&!${userOne}`);
  assert.match(await evaluate(`${section('selection')}.querySelector('p').textContent`),/Selected: 1/);
  await click(button(selectable,'Previous page'));await waitFor(`${current(selectable)}==='1'&&${userOne}?.checked===true`);
  const playground=section('playground'),options=i=>`${playground}.querySelectorAll('select')[${i}]`,playgroundNav=nav('playground','Playground user pages');
  await choose(options(0),3);await waitFor(`${playgroundNav}.querySelectorAll('[role="radio"]').length===5`);
  await choose(options(2),1);await waitFor(`${playgroundNav}.parentElement.style.justifyContent==='flex-start'&&getComputedStyle(${playgroundNav}.parentElement).justifyContent==='flow-start'`);const start=await evaluate(`${playgroundNav}.getBoundingClientRect().left`);
  await choose(options(2),2);await waitFor(`${playgroundNav}.parentElement.style.justifyContent==='flex-end'&&getComputedStyle(${playgroundNav}.parentElement).justifyContent==='flow-end'`);assert.ok(await evaluate(`${playgroundNav}.getBoundingClientRect().left`)>start);
  await choose(options(1),3);await waitFor(`!${playgroundNav}`);assert.equal(await evaluate(firstUser('playground')),'User 1');

  const retained=section('retained-default');assert.equal(await evaluate(`${retained}.querySelector('nav').getAttribute('aria-label')`),'Table pagination');assert.equal(await evaluate(`${retained}.querySelector('select')`),null);
  assert.equal(await evaluate(`${retained}.querySelector('[aria-label="Go to page 4"]')!==null`),true);assert.equal(await evaluate(`${retained}.querySelector('[aria-label="Go to page 5"]')`),null);
  for(const [name,base] of [['retained-both','Table pagination'],['retained-custom','Inventory pages']]) {
    assert.deepEqual(await evaluate(`Array.from(${section(name)}.querySelectorAll('nav'),n=>n.getAttribute('aria-label'))`),[`${base} (top)`,`${base} (bottom)`]);
    for(const side of ['top','bottom'])await axName(`#table-pagination-${name} nav[aria-label="${base} (${side})"]`,`${base} (${side})`);
  }
  const custom=section('retained-custom');assert.deepEqual(await evaluate(`Array.from(${custom}.querySelector('select').options,o=>o.value).filter(Boolean)`),['7','10','11']);
  await choose(`${custom}.querySelector('select')`,11);await waitFor(`${custom}.querySelector('[data-pagination-state]').textContent==='1:11'`);
  assert.equal(await evaluate(`${custom}.querySelector('[data-pagination-requests]').textContent`),'size:11,page:1');
  assert.deepEqual(await evaluate(`Array.from(${custom}.querySelectorAll('select'),s=>s.value)`),['11','11']);assert.deepEqual(await evaluate(`Array.from(${custom}.querySelectorAll('nav'),n=>n.dataset.size)`),['md','md']);
  await click(`${custom}.querySelector('[aria-label="Go to page 3"]')`);await waitFor(`${custom}.querySelector('[data-pagination-state]').textContent==='3:11'`);
  assert.equal(await evaluate(`${custom}.querySelector('table').tBodies[0].rows.length`),13);
  assert.equal(await evaluate(`${custom}.querySelector('table').tBodies[0].rows[0].textContent`),'Retained row 1');assert.equal(await evaluate(`${custom}.querySelector('table').tBodies[0].rows[12].textContent`),'Retained row 13');assert.equal(await evaluate(`${custom}.querySelectorAll('[aria-current="page"]').length`),2);
  assert.ok(await evaluate(`Array.from(document.querySelectorAll('#use-table-pagination-examples [data-plugin-stable]')).every(e=>e.dataset.pluginStable==='true')`));
  assert.deepEqual(exceptions,[]);
  console.log('useTablePagination: recovered assertion union, native page/selection commands, slot placement/alignment, scoped AX, cursor bounds, selector callback order and caller-owned rows passed');
}

if(import.meta.url===pathToFileURL(process.argv[1]).href){
  assert.ok(process.env.SHOWCASE_URL,'SHOWCASE_URL is required');
  await withTarget(async t=>{console.log('useTablePagination engine:',t.browser.Browser);await t.send('Page.navigate',{url:process.env.SHOWCASE_URL});await checkTablePagination(t);});
}
