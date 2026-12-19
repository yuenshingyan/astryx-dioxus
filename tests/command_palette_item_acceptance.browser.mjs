import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send,evaluate,waitFor,exceptions})=>{
  await send('Page.navigate',{url:process.env.SHOWCASE_URL});
  await send('Page.bringToFront');
  const scope=`document.getElementById('command-palette-item-examples')`;
  const picker=`document.getElementById('command-palette-item-picker')`;
  const input=`${picker}.querySelector('input')`;
  const row=value=>`${picker}.querySelector('[role="option"][data-value="${value}"]')`;
  const probe=`document.getElementById('command-item-probe-row')`;
  const events=`JSON.parse(document.getElementById('command-item-probe-events').textContent)`;
  const click=async expr=>{
    const point=await evaluate(`(()=>{const e=${expr};e.scrollIntoView({block:'center'});const r=e.getBoundingClientRect();const x=r.x+r.width/2,y=r.y+r.height/2;return{x,y,hits:e.contains(document.elementFromPoint(x,y))}})()`);
    assert.ok(point.hits,'trusted pointer must hit the intended item/control');
    const {x,y}=point;for(const type of ['mousePressed','mouseReleased'])await send('Input.dispatchMouseEvent',{type,x,y,button:'left',clickCount:1});
  };
  const key=async(name,code)=>{for(const type of ['keyDown','keyUp'])await send('Input.dispatchKeyEvent',{type,key:name,code:name,windowsVirtualKeyCode:code});};
  try { await waitFor(`${scope} && ${row('beta')} && document.getElementById('command-item-probe-mounts').textContent==='1'`); }
  catch(error) { console.error('Item readiness',await evaluate(`({mounts:document.getElementById('command-item-probe-mounts')?.textContent,picker:document.getElementById('command-palette-item-picker')?.innerText,inline:document.getElementById('command-palette-item-inline')?.innerText})`),exceptions);throw error; }
  assert.deepEqual(await evaluate(`[...document.querySelectorAll('#command-palette-item-inline [role=option]')].map(e=>[e.dataset.value,e.querySelector('[data-type="body"]')?.textContent,[...e.querySelectorAll('kbd')].map(k=>k.textContent)])`),[
    ['save','Save File',await evaluate(`document.querySelector('#command-palette-item-inline [data-value="save"] kbd').textContent`),'S'],
    ['find','Find in Files',await evaluate(`document.querySelector('#command-palette-item-inline [data-value="save"] kbd').textContent`),await evaluate(`document.querySelector('#command-palette-item-inline [data-value="find"] kbd:nth-child(2)').textContent`),'F'],
    ['palette','Command Palette',await evaluate(`document.querySelector('#command-palette-item-inline [data-value="save"] kbd').textContent`),await evaluate(`document.querySelector('#command-palette-item-inline [data-value="find"] kbd:nth-child(2)').textContent`),'P'],
    ['terminal','Toggle Terminal',await evaluate(`document.querySelector('#command-palette-item-inline [data-value="terminal"] kbd').textContent`),'`'],
    ['sidebar','Toggle Sidebar',await evaluate(`document.querySelector('#command-palette-item-inline [data-value="save"] kbd').textContent`),'B'],
  ].map(([id,label,...keys])=>[id,label,keys]));
  // Display aliases have independent assertions; source replay also formats them.
  const isApple=await evaluate(`/Mac|iPhone|iPad|iPod/.test(navigator.platform)`);
  assert.equal(await evaluate(`document.querySelector('#command-palette-item-inline [data-value="save"] kbd').textContent`),isApple?'⌘':'Ctrl');
  assert.equal(await evaluate(`document.querySelector('#command-palette-item-inline [data-value="find"] kbd:nth-child(2)').textContent`),isApple?'⇧':'Shift');
  assert.equal(await evaluate(`document.querySelector('#command-palette-item-inline [data-value="terminal"] kbd').textContent`),isApple?'⌃':'Ctrl');

  await evaluate(`(()=>{const original=Element.prototype.scrollIntoView;window.itemScrolls=[];Element.prototype.scrollIntoView=function(options){if(this.classList.contains('astryx-command-palette-item'))itemScrolls.push({id:this.id,options});return original.call(this,options);};window.restoreItemScroll=()=>Element.prototype.scrollIntoView=original;})()`);
  assert.equal(await evaluate(`document.getElementById('command-item-inline-scroll-host').scrollTop`),0,'initial standalone highlight inside inline Dialog must not scroll');
  // Separate updates exercise an actual false->true transition.
  await evaluate(`document.getElementById('command-item-inline-toggle').click()`);
  await waitFor(`!document.getElementById('command-item-inline-row').hasAttribute('data-highlighted')`);
  await evaluate(`document.getElementById('command-item-inline-toggle').click()`);
  await waitFor(`itemScrolls.some(s=>s.id==='command-item-inline-row')`);
  assert.equal(await evaluate(`itemScrolls.filter(s=>s.id==='command-item-inline-row').length`),1);
  await evaluate(`document.getElementById('command-item-toggle-highlight').click()`);
  await waitFor(`${probe}.hasAttribute('data-highlighted') && document.getElementById('command-item-scroll-host').scrollTop>0`);
  assert.deepEqual(await evaluate(`itemScrolls.filter(s=>s.id==='command-item-probe-row').map(s=>s.options)`),[{block:'nearest'}]);
  await click(probe);
  await waitFor(`${events}.length===2`);
  assert.deepEqual(await evaluate(events),['click','select:probe']);
  await evaluate(`document.getElementById('command-item-toggle-cancel').click()`);
  await click(probe);
  await waitFor(`${events}.length===3`);
  assert.deepEqual(await evaluate(events),['click','select:probe','click']);
  await evaluate(`document.getElementById('command-item-toggle-disabled').click()`);
  await waitFor(`${probe}.getAttribute('aria-disabled')==='true'`);
  await click(probe);
  await evaluate(`new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)))`);
  assert.equal(await evaluate(`${events}.length`),3,'disabled suppresses own click as well as selection');
  await evaluate(`document.getElementById('command-item-toggle-disabled').click();document.getElementById('command-item-toggle-cancel').click();${probe}.focus()`);
  await key('Enter',13);
  assert.equal(await evaluate(`${events}.length`),3,'standalone item has no Enter selection model');

  await send('Emulation.setTouchEmulationEnabled',{enabled:true,maxTouchPoints:1});
  await waitFor(`matchMedia('(pointer: coarse)').matches`);
  const touchPoint=await evaluate(`(()=>{${probe}.scrollIntoView({block:'center'});const r=${probe}.getBoundingClientRect();return{x:r.x+r.width/2,y:r.y+r.height/2,id:91}})()`);
  await send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[touchPoint]});
  await waitFor(`${probe}.getAttribute('data-astryx-press')==='on'`);
  assert.notEqual(await evaluate(`getComputedStyle(${probe}).backgroundImage`),'none','believed touch uses shared press image');
  await send('Input.dispatchTouchEvent',{type:'touchCancel',touchPoints:[]});
  await waitFor(`!${probe}.hasAttribute('data-astryx-press')`);
  assert.equal(await evaluate(`${events}.length`),3,'cancelled touch does not activate');
  await send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[touchPoint]});
  await send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});
  await waitFor(`${events}.length===5`);
  assert.deepEqual((await evaluate(events)).slice(-2),['click','select:probe']);
  await send('Emulation.setTouchEmulationEnabled',{enabled:false});

  const states=()=>evaluate(`[...${picker}.querySelectorAll('[role=option]')].map(e=>[e.dataset.value,e.hasAttribute('data-highlighted'),e.getAttribute('aria-selected'),e.getAttribute('aria-disabled')])`);
  assert.deepEqual(await states(),[['alpha',false,'false',null],['disabled',false,'false','true'],['beta',true,'true',null],['gamma',false,'false',null]]);
  await evaluate(`${input}.scrollIntoView({block:'center'});${input}.focus();window.itemScrolls=[];const list=${picker}.querySelector('[role=listbox]');list.style.maxHeight='80px';list.style.overflowY='auto';list.scrollTop=0`);
  const outerScroll=await evaluate('[scrollX,scrollY]');
  await key('PageDown',34);
  await waitFor(`(()=>{const l=${picker}.querySelector('[role=listbox]'),r=${row('gamma')}.getBoundingClientRect(),b=l.getBoundingClientRect();return ${row('gamma')}.hasAttribute('data-highlighted')&&l.scrollTop>0&&r.top>=b.top&&r.bottom<=b.bottom})()`);
  assert.deepEqual(await evaluate('[scrollX,scrollY]'),outerScroll,'keyboard reveals active result without scrolling outer page');
  const listScroll=await evaluate(`${picker}.querySelector('[role=listbox]').scrollTop`);
  const hover=await evaluate(`(()=>{const r=${row('beta')}.getBoundingClientRect();return{x:r.x+r.width/2,y:r.y+r.height/2}})()`);
  await send('Input.dispatchMouseEvent',{type:'mouseMoved',...hover});
  await waitFor(`${row('beta')}.hasAttribute('data-highlighted')`);
  await evaluate('new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)))');
  assert.equal(await evaluate(`${picker}.querySelector('[role=listbox]').scrollTop`),listScroll,'hover does not scroll the overflowing list');
  assert.deepEqual(await evaluate('[scrollX,scrollY]'),outerScroll);
  await key('ArrowUp',38);
  await waitFor(`${row('alpha')}.hasAttribute('data-highlighted')`);
  assert.deepEqual(await states(),[['alpha',true,'false',null],['disabled',false,'false','true'],['beta',false,'true',null],['gamma',false,'false',null]]);
  assert.equal(await evaluate(`${input}.getAttribute('aria-activedescendant')===${row('alpha')}.id && document.activeElement===${input}`),true);
  assert.deepEqual(await evaluate('itemScrolls'),[],'in-palette items must not add a second scrollIntoView owner');
  assert.equal(await evaluate(`(()=>{const r=${row('alpha')}.getBoundingClientRect(),l=${picker}.querySelector('[role=listbox]').getBoundingClientRect();return r.top>=l.top&&r.bottom<=l.bottom})()`),true,'upward keyboard movement reveals active row');
  assert.deepEqual(await evaluate('[scrollX,scrollY]'),outerScroll);
  assert.equal(await evaluate(`${row('beta')}.getAttribute('aria-selected')`),'true');
  await key('Enter',13);
  await waitFor(`document.getElementById('command-item-picker-requested').textContent==='alpha' && document.getElementById('command-item-picker-closes').textContent==='1'`);
  assert.equal(await evaluate(`document.getElementById('command-item-picker-value').textContent`),'beta','activation does not commit a controlled picker value');
  assert.equal(await evaluate(`${events}.length`),5,'palette keyboard activation does not activate the standalone on_select handler');
  await click(`document.getElementById('command-item-picker-open')`);
  await waitFor(row('beta'));
  await click(row('disabled'));
  assert.equal(await evaluate(`document.getElementById('command-item-picker-closes').textContent`),'1');
  await click(row('gamma'));
  await waitFor(`document.getElementById('command-item-picker-requested').textContent==='gamma' && document.getElementById('command-item-picker-closes').textContent==='2'`);
  await click(`document.getElementById('command-item-picker-commit')`);
  await click(`document.getElementById('command-item-picker-open')`);
  await waitFor(`${row('gamma')}?.getAttribute('aria-selected')==='true'`);
  const ids=await evaluate(`[...${picker}.querySelectorAll('[role=option]')].map(e=>e.id)`);
  assert.equal(new Set(ids).size,4);
  assert.ok(ids.every(Boolean));
  assert.equal(await evaluate(`${input}.getAttribute('aria-controls')===${picker}.querySelector('[role=listbox]').id`),true);

  const {root:domRoot}=await send('DOM.getDocument',{depth:-1,pierce:true});
  const {nodeId}=await send('DOM.querySelector',{nodeId:domRoot.nodeId,selector:'#command-palette-item-picker [data-value="gamma"]'});
  const {node}=await send('DOM.describeNode',{nodeId});
  const {nodes}=await send('Accessibility.getPartialAXTree',{backendNodeId:node.backendNodeId,fetchRelatives:false});
  const ax=nodes.find(n=>n.backendDOMNodeId===node.backendNodeId&&!n.ignored);
  assert.equal(ax?.role?.value,'option');
  assert.ok(ax.name.value.includes('Gamma command'));
  assert.equal(ax.properties.find(p=>p.name==='selected')?.value.value,true);
  assert.equal(await evaluate(`${scope}.querySelectorAll('[role=option] :is(button,a[href],input,select,textarea,[tabindex])').length`),0,'all item slots remain non-interactive');
  await evaluate('restoreItemScroll()');
  assert.deepEqual(exceptions,[]);
  console.log('CommandPaletteItem acceptance: optional/context states, identity/AX, native callback/cancellation/disabled/keyboard routing, one scroll owner and both named templates passed');
});
