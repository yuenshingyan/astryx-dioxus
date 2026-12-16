import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

const url=process.env.TABLE_STICKY_COLUMNS_URL;
assert.ok(url,'TABLE_STICKY_COLUMNS_URL is required for compiled sticky-column lifetime checks.');
await withTarget(async({browser,send,evaluate,waitFor,exceptions})=>{
  console.log(`useTableStickyColumns lifecycle engine: ${browser.Browser}`);
  const table=`document.getElementById('sticky-probe-table')`;
  const port=`${table}.closest('.astryx-table-scroll-wrapper')`;
  const click=id=>evaluate(`document.getElementById('${id}').click()`);
  const frames=()=>evaluate('new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)))');
  const input=async(id,text)=>{
    await evaluate(`document.getElementById('${id}').focus();document.getElementById('${id}').select()`);
    if(text)await send('Input.insertText',{text});
    else for(const type of ['keyDown','keyUp'])await send('Input.dispatchKeyEvent',{type,key:'Backspace',code:'Backspace',windowsVirtualKeyCode:8});
    await frames();
  };
  const active=()=>evaluate(`stickyObservers.filter(e=>e.active).map(e=>e.kind).sort()`);
  const pins=expected=>waitFor(`${table}?.rows.length===4 && Array.from(${table}.rows,row=>JSON.stringify(Array.from(row.cells,c=>c.getAttribute('data-astryx-table-pin')))).every(value=>value===${JSON.stringify(JSON.stringify(expected))})`);
  const offsets=()=>evaluate(`(()=>{const cells=Array.from(${table}.tHead.rows[0].cells);return Array.from(${table}.rows).every(row=>Array.from(row.cells).every((cell,index)=>{const side=cell.getAttribute('data-astryx-table-pin');if(!side)return true;const neighbors=side==='start'?cells.slice(0,index):cells.slice(index+1);return Math.abs(parseFloat(getComputedStyle(cell)[side==='start'?'insetInlineStart':'insetInlineEnd'])-neighbors.reduce((sum,c)=>sum+c.getBoundingClientRect().width,0))<0.5}))})()`);
  await send('Network.enable');await send('Network.setBlockedURLs',{urls:['https://*']});
  await send('Page.bringToFront');await send('Emulation.setFocusEmulationEnabled',{enabled:true});
  await send('Emulation.setEmulatedMedia',{features:[{name:'prefers-reduced-motion',value:'reduce'}]});
  await send('Page.addScriptToEvaluateOnNewDocument',{source:`(()=>{
    window.stickyObservers=[];
    for(const [name,kind] of [['MutationObserver','mutation'],['ResizeObserver','resize']]){
      const Native=window[name];
      window[name]=class extends Native {
        constructor(callback){
          const entry={kind,active:false,disconnects:0,deliveries:0};
          super((records,observer)=>{entry.deliveries++;callback(records,observer)});
          this.entry=entry;entry.fire=()=>callback([],this);
        }
        observe(target,options){
          if(target.id==='sticky-probe-table' && (kind==='resize'||options?.attributeFilter?.includes('data-column-key'))){
            this.entry.active=true;if(!stickyObservers.includes(this.entry))stickyObservers.push(this.entry);
          }
          return super.observe(target,options);
        }
        disconnect(){this.entry.active=false;this.entry.disconnects++;return super.disconnect()}
      }
    }
  })()`});
  await send('Page.navigate',{url});
  await waitFor(`${table}?.rows.length===4 && ${port}.hasAttribute('data-scrollable-inline') && document.hasFocus()`);
  await pins([null,null,null,null,null]);
  assert.deepEqual(await active(),[],'true empty config creates no active sticky observer');
  await input('sticky-start','c|a');await pins(['start','start','start',null,null]);
  await waitFor(`stickyObservers.filter(e=>e.active).length===2`);
  assert.deepEqual(await active(),['mutation','resize']);assert.equal(await offsets(),true);
  const observerCount=await evaluate('stickyObservers.length');
  await input('sticky-start','unknown');await pins([null,null,null,null,null]);
  await input('sticky-start','c');await input('sticky-end','b');await pins(['start','start','start','end','end']);
  assert.equal(await offsets(),true);
  assert.equal(await evaluate(`${table}.querySelectorAll('[data-astryx-table-pin-seam]').length`),0,'overlapping runs resolve to start and leave no middle seam');
  await input('sticky-start','   ');await input('sticky-end','   ');await pins([null,null,null,null,null]);
  assert.deepEqual(await active(),['mutation','resize'],'unmatched whitespace keys remain literal keys, not an empty config');
  assert.equal(await evaluate(`${table}.querySelector('[style*="--_table-sticky"], [data-astryx-table-pin-seam]')`),null);
  await input('sticky-start','');await input('sticky-end','');
  await waitFor('stickyObservers.every(e=>!e.active)');
  await input('sticky-start','c|a|c');await pins(['start','start','start',null,null]);
  await waitFor('stickyObservers.filter(e=>e.active).length===2');
  assert.equal(await evaluate('stickyObservers.length'),observerCount,'clear/re-enable reuses the original controller/observers');
  const oldInset=await evaluate(`getComputedStyle(${table}.tBodies[0].rows[0].cells[2]).insetInlineStart`);
  await click('sticky-width');await waitFor(`getComputedStyle(${table}.tBodies[0].rows[0].cells[2]).insetInlineStart!==${JSON.stringify(oldInset)}`);
  assert.equal(await offsets(),true,'real Rust width changes update cumulative measured offsets');
  await evaluate(`document.getElementById('sticky-probe-host').style.transform='scale(1.25)';document.getElementById('sticky-probe-host').style.transformOrigin='top left';${port}.scrollLeft=0`);
  await frames();
  const scaledCenterBefore=await evaluate(`${table}.tBodies[0].rows[0].cells[3].getBoundingClientRect().left`);
  await evaluate(`${port}.scrollLeft=120`);await waitFor(`${port}.scrollLeft>=100`);await frames();
  assert.equal(await evaluate(`Array.from(${table}.rows).every(row=>{const cells=Array.from(row.cells).slice(0,3).map(cell=>cell.getBoundingClientRect());return Math.abs(cells[0].left-${port}.getBoundingClientRect().left)<1.5 && cells.slice(1).every((rect,index)=>Math.abs(rect.left-cells[index].right)<1.5)})`),true,'scaled pins stay viewport-anchored and contiguous; CSS insets must not use transformed bounding widths');
  assert.ok(Math.abs(await evaluate(`${table}.tBodies[0].rows[0].cells[3].getBoundingClientRect().left`)-scaledCenterBefore)>100,'unpinned content actually scrolls while the scaled prefix stays anchored');
  await evaluate(`document.getElementById('sticky-probe-host').style.transform='none'`);await frames();
  await click('sticky-reverse');await pins(['start','start','start','start','start']);
  assert.deepEqual(await evaluate(`Array.from(${table}.tHead.rows[0].cells,c=>c.dataset.columnKey)`),['e','d','c','b','a']);
  assert.equal(await offsets(),true,'the matching a key moves last, extending the contiguous run across all reordered columns');
  await input('sticky-start','c');await pins(['start','start','start',null,null]);
  // Actual DOM mutations at the documented data-column-key boundary. These are
  // not claims that the Rust TableData API supplies merged/detail rows.
  await input('sticky-start','namespace:項目');await pins([null,null,null,null,null]);
  await evaluate(`${table}.tHead.rows[0].cells[2].setAttribute('data-column-key','namespace:項目')`);
  await pins(['start','start','start',null,null]);
  await input('sticky-start',' ');await pins([null,null,null,null,null]);
  await evaluate(`${table}.tHead.rows[0].cells[2].setAttribute('data-column-key',' ')`);
  await pins(['start','start','start',null,null]);
  await evaluate(`(()=>{const body=${table}.tBodies[0];const row=body.insertRow();row.id='sticky-span';row.insertCell().colSpan=5;row.cells[0].textContent='Boundary detail';const bad=body.insertRow();bad.id='sticky-short';bad.insertCell().textContent='Short boundary row'})()`);
  await frames();
  assert.equal(await evaluate(`document.getElementById('sticky-span').querySelector('[data-astryx-table-pin]')`),null);
  assert.equal(await evaluate(`document.getElementById('sticky-short').querySelector('[data-astryx-table-pin]')`),null);
  await evaluate(`document.getElementById('sticky-span').remove();document.getElementById('sticky-short').remove()`);
  await pins(['start','start','start',null,null]);
  await click('sticky-reverse');await input('sticky-start','a');await input('sticky-end','e');await pins(['start',null,null,null,'end']);
  await evaluate(`${port}.scrollLeft=0`);await waitFor(`${port}.hasAttribute('data-scroll-inline-start')`);
  const renders=await evaluate(`document.getElementById('sticky-probe').dataset.renders`);
  const center=await evaluate(`(()=>{const r=${port}.getBoundingClientRect();return {x:r.x+r.width/2,y:r.y+r.height/2}})()`);
  await send('Input.dispatchMouseEvent',{type:'mouseMoved',...center});
  await send('Input.dispatchMouseEvent',{type:'mouseWheel',deltaX:120,deltaY:0,...center});
  await waitFor(`${port}.scrollLeft>40 && !${port}.hasAttribute('data-scroll-inline-start')`);
  assert.equal(await evaluate(`getComputedStyle(${table}.tHead.rows[0].cells[0],'::after').opacity`),'1');
  await frames();assert.equal(await evaluate(`document.getElementById('sticky-probe').dataset.renders`),renders,'native scrolling never rerenders the caller');

  // Expected values come from the pinned Core and Neutral sources. Let CSSOM
  // normalize their color serialization; do not derive expected tint from the port token.
  for(const [theme,mode,color] of [['core','light','rgba(5, 54, 89, 0.1)'],['core','dark','rgba(0, 0, 0, 0.3)'],['neutral','dark','#0000004d'],['neutral','light','#0000001a']]){
    const current=await evaluate(`(()=>{const e=${table}.closest('[data-astryx-theme]');return [e.dataset.astryxTheme,getComputedStyle(e).colorScheme]})()`);
    if(current[0]!==theme)await click('sticky-theme');
    if(current[1]!==mode)await click('sticky-mode');
    await waitFor(`${table}.closest('[data-astryx-theme]').dataset.astryxTheme==='${theme}' && getComputedStyle(${table}).colorScheme==='${mode}'`);
    const expected=await evaluate(`(()=>{const e=document.createElement('span');e.style.backgroundColor=${JSON.stringify(color)};document.body.append(e);const value=getComputedStyle(e).backgroundColor;e.remove();return value})()`);
    assert.equal(await evaluate(`${table}.querySelectorAll('[data-astryx-table-pin-seam]').length`),8,'each header/body row has both edge seams');
    assert.equal(await evaluate(`Array.from(${table}.querySelectorAll('[data-astryx-table-pin-seam]'),cell=>getComputedStyle(cell,'::after')).every(style=>style.backgroundImage.includes(${JSON.stringify(expected)}) && style.opacity==='1' && style.width==='6px' && style.pointerEvents==='none')`),true,`${theme}/${mode} visible header/body shadows use the pinned shared token`);
    assert.equal(await offsets(),true);
  }
  const ax=(await send('Accessibility.getFullAXTree')).nodes;
  assert.equal(ax.filter(n=>!n.ignored&&n.role?.value==='table'&&n.name?.value==='Sticky boundary table').length,1);
  await evaluate(`window.oldStickyTable=${table};window.oldStickyObservers=[...stickyObservers]`);
  await click('sticky-mount');await waitFor(`${table}===null && oldStickyObservers.every(e=>!e.active)`);
  assert.equal(await evaluate(`oldStickyTable.querySelector('[data-astryx-table-pin], [data-astryx-table-pin-seam], [style*="--_table-sticky"]')`),null,'drop clears retained detached cells as well as disconnecting observers');
  // Explicit queued observer callback simulation, not a native delivery.
  await evaluate('oldStickyObservers.forEach(e=>e.fire())');await frames();
  assert.equal(await evaluate(`oldStickyTable.querySelector('[data-astryx-table-pin]')`),null);
  await click('sticky-mount');await pins(['start',null,null,null,'end']);
  await waitFor('stickyObservers.filter(e=>e.active).length===2');
  assert.equal(await evaluate(`stickyObservers.length`),observerCount+2);
  await evaluate('oldStickyObservers.forEach(e=>e.fire())');await frames();
  await pins(['start',null,null,null,'end']);assert.equal(await offsets(),true);
  await click('sticky-mount');await waitFor('stickyObservers.every(e=>!e.active)');
  assert.deepEqual(exceptions,[]);
  console.log('useTableStickyColumns compiled lifecycle: empty/unknown/blank/duplicate/overlap keys, Rust resize/reorder, DOM boundary rows, native wheel, Core/Neutral tint, AX and observer teardown/remount passed');
});
