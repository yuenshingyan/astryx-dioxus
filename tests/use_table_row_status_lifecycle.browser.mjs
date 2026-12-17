import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';
import {checkRowStatus} from './use_table_row_status.browser.mjs';
import {sourceIconXml,svgTreeFunction} from './fixtures/row-status/source-icons.mjs';

assert.ok(process.env.TABLE_ROW_STATUS_URL, 'TABLE_ROW_STATUS_URL is required');
await withTarget(async t => {
 const {send,evaluate,waitFor}=t;
 console.log('useTableRowStatus lifecycle engine:',t.browser.Browser);
 await send('Page.navigate',{url:process.env.TABLE_ROW_STATUS_URL});
 await send('Page.bringToFront');
 await send('Emulation.setFocusEmulationEnabled',{enabled:true});
 await checkRowStatus(t);
 const raf=()=>evaluate('new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))');
 const click=async expression=>{
  await evaluate(`(${expression}).scrollIntoView({block:'center',behavior:'instant'})`);await raf();
  const p=await evaluate(`(()=>{const e=${expression};window.__statusExpected=e;window.__statusClick=null;document.addEventListener('click',v=>window.__statusClick={trusted:v.isTrusted,matches:v.composedPath().includes(window.__statusExpected)},{once:true,capture:true});const r=e.getBoundingClientRect();return{x:r.x+r.width/2,y:r.y+r.height/2};})()`);
  await send('Input.dispatchMouseEvent',{type:'mouseMoved',...p});await send('Input.dispatchMouseEvent',{type:'mousePressed',button:'left',clickCount:1,...p});await send('Input.dispatchMouseEvent',{type:'mouseReleased',button:'left',clickCount:1,...p});await raf();
  assert.deepEqual(await evaluate('window.__statusClick'),{trusted:true,matches:true});
 };
 const knob=name=>click(`document.getElementById('row-status-${name}')`);
 const tokenPaint=`(element,token)=>{const p=document.createElement('span');p.style.cssText='position:absolute;width:0;height:0;color:var('+token+')';element.append(p);const color=getComputedStyle(p).color;p.remove();return color;}`;
 const matrix=`document.getElementById('row-status-matrix')`;
 assert.equal(await evaluate(matrix),null,'closed matrix must not mount unused Tooltip controllers');
 await click("document.querySelector('#row-status-matrix-disclosure > summary')");await waitFor(`${matrix}?.offsetWidth>0`);
 const expectedIcons=await evaluate(`(()=>{const tree=${svgTreeFunction};return Object.fromEntries(Object.entries(${JSON.stringify(sourceIconXml)}).map(([name,xml])=>{const doc=new DOMParser().parseFromString(xml,'image/svg+xml');if(doc.querySelector('parsererror'))throw new Error('Invalid pinned SVG '+name);return[name,tree(doc.documentElement)];}));})()`);
 const actualIcons=await evaluate(`(()=>{const tree=${svgTreeFunction};return Object.fromEntries(Array.from(${matrix}.tBodies[0].rows).filter(r=>r.cells[1].textContent.startsWith('glyph ')||r.cells[1].textContent.startsWith('semantic ')).map(r=>[r.cells[1].textContent,tree(r.cells[0].querySelector('svg'))]));})()`);
 assert.equal(Object.keys(actualIcons).length,32);
 for(const [label,actual] of Object.entries(actualIcons))assert.deepEqual(actual,expectedIcons[label.slice(label.indexOf(' ')+1)],label+' exact pinned SVG structure');
 const themed=async(innerPrefix)=>{
  for(const [id,prefix] of [['outer','outer'],['inner',innerPrefix],['after','outer']]) {
   const actual=await evaluate(`Array.from(document.getElementById('row-status-theme-${id}').tBodies[0].rows,r=>{const m=r.cells[0].querySelector('[role=img]'),s=m.querySelector('svg');return {outcome:r.cells[1].textContent,label:m.getAttribute('aria-label'),glyph:s.dataset.themeGlyph,size:s.dataset.requestSize,variant:s.getAttribute('data-request-variant')};})`);
   assert.deepEqual(actual,['success','warning','error'].map(outcome=>({outcome,label:'Themed '+outcome,glyph:prefix+'-'+outcome,size:'xsm',variant:null})));
  }
 };
 await themed('inner');await knob('theme-replace');await themed('outer');await knob('theme-replace');await themed('inner');
 const paints=[['accent','accent','accentIcon'],['success','green','success'],['error','red','error'],['warning','orange','warning'],['red','red','red'],['orange','orange','warning'],['green','green','green'],['yellow','yellow','warning'],['blue','blue','blue'],['gray','gray','gray']];
 const inspectMatrix=async rawVariable=>{
  const rows=await evaluate(`(()=>{const paint=${tokenPaint};return Array.from(${matrix}.tBodies[0].rows,r=>{const cell=r.cells[0],m=cell.querySelector('[role=img]'),dot=m?.querySelector('.astryx-table-row-status__dot'),svg=m?.querySelector('svg');return {name:r.cells[1].textContent,cellWidth:cell.getBoundingClientRect().width,label:m?.getAttribute('aria-label')??null,svg:!!svg,dot:!!dot,glyph:svg?svg.children.length:0,hiddenSvg:svg?.getAttribute('aria-hidden')??null,box:dot?[dot.getBoundingClientRect().width,dot.getBoundingClientRect().height,getComputedStyle(dot).borderRadius]:null,color:dot?getComputedStyle(dot).backgroundColor:svg?getComputedStyle(svg).color:null,tokens:{...Object.fromEntries(['accent','green','red','orange','yellow','blue','gray','success','error','warning'].map(n=>[n,paint(cell,'--color-icon-'+n)])),accentIcon:paint(cell,'--color-accent')}};});})()`);
  assert.equal(rows.length,61);for(const r of rows)assert.equal(r.cellWidth,28,r.name+' exact gutter');
  for(const [name,dotToken,iconToken] of paints){
   const dot=rows.find(r=>r.name===name+' dot'),icon=rows.find(r=>r.name===name+' icon');
   assert.equal(dot.label,dot.name);assert.equal(dot.svg,false);assert.equal(dot.dot,true);assert.deepEqual(dot.box,[8,8,'50%']);assert.equal(dot.color,dot.tokens[dotToken],dot.name);
   assert.equal(icon.label,icon.name);assert.equal(icon.svg,true);assert.equal(icon.dot,false);assert.ok(icon.glyph>0);assert.equal(icon.hiddenSvg,'true');assert.equal(icon.color,icon.tokens[iconToken],icon.name);
  }
  for(const name of ['success','warning','error']){const r=rows.find(r=>r.name==='semantic '+name);assert.equal(r.svg,true);assert.equal(r.dot,false);assert.equal(r.color,r.tokens[name]);}
  for(const [paint,expected] of [['rgb(98, 43, 129)','rgb(98, 43, 129)'],['var(--project-status-paint)',rawVariable]])for(const mode of ['dot','icon']){const r=rows.find(r=>r.name===paint+' '+mode);assert.equal(r.color,expected);assert.equal(r.svg,mode==='icon');assert.equal(r.dot,mode==='dot');}
  const glyphs=rows.filter(r=>r.name.startsWith('glyph '));assert.equal(glyphs.length,29);for(const r of glyphs){assert.ok(r.svg&&r.glyph>0,r.name);assert.equal(r.color,r.tokens.blue);assert.equal(r.hiddenSvg,'true');}
  for(const name of ['Empty','Blank label','Empty semantic label','Empty custom label','Blank custom label']){const r=rows.find(r=>r.name===name);assert.equal(r.label,null);assert.equal(r.svg,false);assert.equal(r.dot,false);}
  return rows;
 };
 const light=await inspectMatrix('rgb(7, 19, 31)');await knob('mode');const dark=await inspectMatrix('rgb(7, 19, 31)');
 assert.notEqual(light.find(r=>r.name==='green dot').color,dark.find(r=>r.name==='green dot').color,'actual Core mode change must alter paint');await knob('mode');
 // Explicit token-mutation diagnostics follow, separate from actual Core paints.
 await evaluate(`(()=>{const e=${matrix};for(const [i,name] of ['accent','green','red','orange','yellow','blue','gray','success','error','warning'].entries())e.style.setProperty('--color-icon-'+name,'rgb('+(21+i)+', '+(41+i)+', '+(61+i)+')');e.style.setProperty('--color-accent','rgb(111, 113, 127)');e.style.setProperty('--project-status-paint','rgb(71, 73, 79)');})()`);
 await inspectMatrix('rgb(71, 73, 79)');
 const axTable=async name=>{
  const {nodes}=await send('Accessibility.getFullAXTree');const byId=new Map(nodes.map(n=>[n.nodeId,n]));const root=nodes.find(n=>!n.ignored&&n.role?.value==='table'&&n.name?.value===name);assert.ok(root,name+' scoped table');
  const walk=n=>(n.childIds??[]).flatMap(id=>{const child=byId.get(id);return child?[child,...walk(child)]:[]});return walk(root).filter(n=>!n.ignored);
 };
 const matrixAX=await axTable('Row status contract matrix');const images=matrixAX.filter(n=>n.role?.value==='image');assert.equal(images.length,56);assert.equal(new Set(images.map(n=>n.name?.value)).size,56);for(const n of images){assert.ok(n.name?.value.trim());assert.equal(n.description?.value??'','');}
 assert.equal(matrixAX.filter(n=>n.role?.value==='columnheader'&&n.name?.value==='Row status').length,1);
 const table=`document.getElementById('row-status-live-table')`,out=`document.getElementById('row-status-observed')`;
 const liveRow=`Array.from(${table}.tBodies[0].rows).find(r=>r.cells[r.cells.length-1].textContent==='Live row')`;
 const marker=`(${liveRow}).cells[0].querySelector('[role=img]')`;
 const checkRows=async reversed=>{
  assert.deepEqual(await evaluate(`Array.from(${table}.tBodies[0].rows,r=>r.cells[r.cells.length-1].textContent)`),reversed?['Empty row','Live row']:['Live row','Empty row']);
  assert.equal(await evaluate(`${table}.tBodies[0].rows.length`),2);
  assert.deepEqual(await evaluate(`Array.from(${table}.tBodies[0].rows,r=>r.querySelector('.astryx-table-row-index').textContent.trim())`),['1','2']);
 };
 const label=()=>evaluate(`${marker}?.getAttribute('aria-label')??null`);
 const calls=async()=>{await knob('calls');return Number(await evaluate(`${out}.textContent`));};
 await checkRows(false);assert.equal(await label(),'Live outcome');assert.equal(await evaluate(`${out}.dataset.initialGetter`),'true');const beforeCalls=await calls();assert.ok(beforeCalls>=2);
 const checkbox=`${table}.querySelector('input')`;
 await evaluate(`window.__statusChange=null;${checkbox}.addEventListener('change',e=>window.__statusChange={trusted:e.isTrusted,checked:e.target.checked},{once:true});${checkbox}.focus()`);
 await send('Input.dispatchKeyEvent',{type:'keyDown',key:' ',code:'Space',text:' ',windowsVirtualKeyCode:32});await send('Input.dispatchKeyEvent',{type:'keyUp',key:' ',code:'Space',windowsVirtualKeyCode:32});
 await waitFor(`${out}.dataset.selected==='true'`);assert.deepEqual(await evaluate('window.__statusChange'),{trusted:true,checked:true});
 await knob('icon');await waitFor(`${marker}?.querySelector('svg circle')!==null`);assert.equal(await evaluate(`getComputedStyle(${marker}.querySelector('svg')).color`),'rgb(37, 59, 83)');assert.equal(await evaluate(`${out}.dataset.initialGetter`),'true');assert.ok(await calls()>beforeCalls,'stable getter re-evaluates current row state');
 await evaluate(`${table}.style.setProperty('--project-live-paint','rgb(89, 97, 101)')`);assert.equal(await evaluate(`getComputedStyle(${marker}.querySelector('svg')).color`),'rgb(89, 97, 101)');
 await knob('label');await waitFor(`${marker}?.getAttribute('aria-label')==='Changed label'`);assert.equal(await evaluate(`(${liveRow}).querySelector('[role=tooltip]').textContent`),'Changed label');
 await knob('dot');assert.equal(await evaluate(`${marker}.querySelector('svg')`),null);assert.equal(await evaluate(`${marker}.style.color`),'');assert.deepEqual(await evaluate(`(()=>{const d=${marker}.querySelector('.astryx-table-row-status__dot');return[d.getBoundingClientRect().width,d.getBoundingClientRect().height,getComputedStyle(d).backgroundColor];})()`),[8,8,await evaluate(`(${tokenPaint})((${liveRow}).cells[0],'--color-icon-orange')`)]);
 for(const kind of ['empty','blank']){await knob(kind);assert.equal(await label(),null);assert.equal(await evaluate(`(${liveRow}).cells[0].children.length`),0);assert.equal(await evaluate(`(${liveRow}).cells.length`),4);}
 await knob('semantic');assert.equal(await label(),'Changed label');
 await knob('getter');assert.equal(await evaluate(`${out}.dataset.initialGetter`),'false');assert.equal(await label(),'Alternate Changed label');await knob('getter');assert.equal(await evaluate(`${out}.dataset.initialGetter`),'true');assert.equal(await label(),'Changed label');
 await knob('reverse');await checkRows(true);assert.equal(await evaluate(`${checkbox}.checked`),true);assert.equal(await label(),'Changed label');
 await knob('language');assert.equal(await evaluate(`${table}.tHead.rows[0].cells[0].textContent`),'État de la ligne');const liveAX=await axTable('Live status rows');assert.equal(liveAX.filter(n=>n.role?.value==='columnheader'&&n.name?.value==='État de la ligne').length,1);assert.equal(liveAX.filter(n=>n.role?.value==='image'&&n.name?.value==='Changed label').length,1);
 await knob('toggle');assert.equal(await evaluate(`${table}.querySelectorAll('.astryx-table-row-status').length`),0);assert.equal(await evaluate(`(${liveRow}).cells.length`),3);await checkRows(true);assert.equal(await evaluate(`${checkbox}.checked`),true);
 await knob('toggle');assert.equal(await evaluate(`(${liveRow}).cells.length`),4);assert.equal(await label(),'Changed label');assert.equal(await evaluate(`${table}.tHead.rows[0].cells[0].textContent`),'État de la ligne');
 await evaluate(`(${marker}).scrollIntoView({block:'center',behavior:'instant'})`);await raf();await waitFor(`${marker}.parentElement.hasAttribute('aria-describedby')`);
 const p=await evaluate(`(()=>{const r=${marker}.getBoundingClientRect();return{x:r.x+r.width/2,y:r.y+r.height/2};})()`);await send('Input.dispatchMouseEvent',{type:'mouseMoved',...p});
 await waitFor(`(${liveRow}).querySelector('[role=tooltip]').matches(':popover-open')`);await evaluate(`window.__oldStatusTip=(${liveRow}).querySelector('[role=tooltip]');window.__oldThemeGlyph=document.getElementById('row-status-theme-inner').querySelector('svg')`);
 await knob('owner');await waitFor(`${table}===null`);assert.equal(await evaluate('window.__oldStatusTip.isConnected'),false);assert.equal(await evaluate('window.__oldThemeGlyph.isConnected'),false);assert.equal(await evaluate("document.querySelectorAll(':popover-open').length"),0);assert.equal(await evaluate('document.activeElement.id'),'row-status-owner');
 await knob('owner');await waitFor(`${table}?.tBodies[0]?.rows.length===2`);await checkRows(false);assert.equal(await label(),'Live outcome');assert.equal(await evaluate(`${out}.dataset.initialGetter`),'true');assert.equal(await evaluate(`${checkbox}.checked`),false);assert.equal(await evaluate(`${table}.tHead.rows[0].cells[0].textContent`),'Row status');assert.equal(await evaluate(`(${liveRow}).querySelector('[role=tooltip]')===window.__oldStatusTip`),false);
 assert.equal(await evaluate(matrix),null,'remounted owner leaves its matrix lazy');
 await click("document.querySelector('#row-status-matrix-disclosure > summary')");await waitFor(`${matrix}?.offsetWidth>0`);await themed('inner');assert.equal(await evaluate("document.getElementById('row-status-theme-inner').querySelector('svg')===window.__oldThemeGlyph"),false);
 assert.deepEqual(t.exceptions,[]);
 console.log('useTableRowStatus: ten dot/icon mappings, 29 exact pinned glyph trees, live nearest-theme factories, actual Core modes/token diagnostics, 56 scoped AX names, stable/replaced getter, live values/paint/labels/localization, native selection/reorder/index and owner disposal/remount passed');
});
