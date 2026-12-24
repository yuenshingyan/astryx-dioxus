import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync, mkdirSync, writeFileSync} from 'node:fs';
import {withTarget} from './card_metrics.mjs';

const directory = new URL('./fixtures/side-nav-item-closure/', import.meta.url);
const provenance = JSON.parse(readFileSync(new URL('source.json',directory),'utf8'));
assert.equal(provenance.pin,'476a3153417dbf75c565f7df05b0784e94ddd59e');
for(const name of ['SideNavItemBasic.tsx','SideNavItemShowcase.tsx','reset.css']) {
  const input=provenance.sources.find(row=>row.path.endsWith('/'+name));
  assert.ok(input,`Pinned input ${name}`);
  assert.equal(createHash('sha256').update(readFileSync(new URL(name,directory))).digest('hex'),input.sha256,`Unchanged pinned input ${name}`);
}
const reset = readFileSync(new URL('reset.css',directory),'utf8');
const reference = `<style>${reset}</style>` + readFileSync(new URL('reference.html',directory),'utf8');
function sourceFrame(kind) {
  const source = readFileSync(new URL(`SideNavItem${kind}.tsx`,directory),'utf8');
  const functions = [...source.matchAll(/function (\w+)\(props:[\s\S]*?\n}\n/g)];
  const icons = functions.map(([body]) => [...body.matchAll(/d="([^"]+)"/g)].map(([,d]) =>
    `<path stroke-linecap="round" stroke-linejoin="round" d="${d}"/>`).join(''));
  assert.equal(icons.length,kind === 'Basic' ? 2 : 3);
  const rows = ['Inbox','Documents',...(kind === 'Showcase' ? ['Settings'] : [])].map((label,index) => {
    const attrs = index === 0 ? 'aria-current="page"' : index === 2 ? 'aria-disabled="true"' : '';
    const tag = index === 2 ? 'button type="button"' : 'a href="#"';
    const close = index === 2 ? 'button' : 'a';
    const badge = index === 0 && kind === 'Showcase' ? '<span class="end"><span class="badge"><span>12</span></span></span>' : '';
    return `<div class="root"><${tag} class="row" ${attrs}><span class="icon"><svg fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" aria-hidden="true">${icons[index]}</svg></span><span class="label">${label}</span>${badge}</${close}></div>`;
  }).join('');
  return reference.replace('__ROWS__',rows);
}
const clip = {x:32,y:32,width:260,height:128,scale:1};
function mount(html, selector, scheme, state, clip) {
  // Retain both complete frames across states. Recreating their DOM on each
  // capture changed Chrome's rounded-rect raster path even in source-self tests.
  const previous=document.getElementById('side-nav-item-capture');
  if(previous){previous.id=previous.dataset.cacheId;previous.style.visibility='hidden';previous.inert=true;}
  const cacheId='side-nav-cache-'+selector+'-'+(html===null?'actual':'reference');
  let stage=document.getElementById(cacheId);
  const isNew=!stage;
  if(isNew)stage=document.createElement('div');
  stage.dataset.cacheId=cacheId;stage.id='side-nav-item-capture';stage.inert=false;
  stage.style.cssText=`position:fixed;z-index:2147483647;left:${clip.x}px;top:${clip.y}px;width:${clip.width}px;height:${clip.height}px;color-scheme:${scheme};background:light-dark(#fff,#1f1f22);font:400 16px/1.5 -apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,Helvetica,Arial,sans-serif;-webkit-font-smoothing:antialiased;`;
  stage.dir='ltr';
  const root=html===null?stage:(stage.shadowRoot??stage.attachShadow({mode:'open'}));
  if(isNew){if(html===null)root.append(document.querySelector(selector).cloneNode(true));else root.innerHTML=html;}
  document.body.append(stage);
  const rows=[...root.querySelectorAll(html === null ? '.astryx-side-nav-item' : '.row')];
  const target=rows[1];
  target.dataset.captureTarget='true';
  if(state === 'focus') rows[0].focus({preventScroll:true});
  const rect=target.getBoundingClientRect();
  const properties=['fontSize','lineHeight','fontWeight','color','backgroundColor','borderRadius','paddingInlineStart','paddingInlineEnd'];
  return {point:{x:rect.x+rect.width/2,y:rect.y+rect.height/2},metrics:rows.map(row=>{
    const r=row.getBoundingClientRect(), s=getComputedStyle(row);
    return {box:[r.x-clip.x,r.y-clip.y,r.width,r.height],style:Object.fromEntries(properties.map(p=>[p,s[p]])),name:row.textContent,isSelected:row.getAttribute('aria-current')==='page'};
  })};
}
function comparePixels(a,b,width,selected) {
  if(a.length!==b.length || a.length%4!==0) throw new Error('Mismatched RGBA buffers');
  let changed=0,painted=0,first=null,cornerPixels=0;
  for(let i=0;i<a.length;i+=4){
    if([0,1,2,3].some(c=>a[i+c]!==a[c]))painted++;
    if([0,1,2,3].every(c=>a[i+c]===b[i+c]))continue;
    const x=i/4%width,y=Math.floor(i/4/width);
    const [left,top,w,h]=selected.box;
    const radius=Math.min(selected.radius,w/2,h/2);
    const dx=Math.min(x-left,left+w-1-x),dy=Math.min(y-top,top+h-1-y);
    // Explicitly approved allowance, calibrated by the preserved source-self
    // failure: at most two selected-row rounded-edge pixels, RGB<=7, exact alpha.
    const isRoundedEdge=dx>=0&&dy>=0&&dx<radius&&dy<radius&&
      Math.abs(Math.hypot(radius-dx-.5,radius-dy-.5)-radius)<=1;
    const isWithinAllowance=isRoundedEdge&&a[i+3]===b[i+3]&&
      [0,1,2].every(c=>Math.abs(a[i+c]-b[i+c])<=7);
    if(isWithinAllowance && ++cornerPixels<=2)continue;
    changed++;first??={x,y,expected:[...a.slice(i,i+4)],actual:[...b.slice(i,i+4)]};
  }
  return {changed,painted,first,cornerPixels};
}
function checkAllowanceBounds() {
  const width=40, selected={box:[4,4,32,32],radius:8};
  const a=new Uint8Array(width*40*4).fill(100);
  const changed=(points,delta=7,channel=0)=>{
    const b=a.slice();for(const [x,y]of points)b[(y*width+x)*4+channel]+=delta;
    return comparePixels(a,b,width,selected);
  };
  assert.equal(changed([[6,6],[33,6]]).changed,0,'two calibrated edge pixels permitted');
  assert.equal(changed([[6,6],[33,6]]).cornerPixels,2);
  assert.equal(changed([[6,6],[33,6],[6,33]]).changed,1,'third corner pixel rejected');
  assert.equal(changed([[6,6]],8).changed,1,'RGB eighth level rejected');
  assert.equal(changed([[6,6]],1,3).changed,1,'any alpha difference rejected');
  for(const point of [[0,0],[12,12],[20,20],[6,3],[6,36]])
    assert.equal(changed([point],1).changed,1,'all other pixels remain exact');
}
checkAllowanceBounds();
async function compare(expected,actual,width,height,selected,comparePixels) {
  async function pixels(data) {
    const image=new Image();image.src='data:image/png;base64,'+data;await image.decode();
    if(image.width!==width||image.height!==height)throw new Error('Unexpected raster dimensions');
    const context=new OffscreenCanvas(width,height).getContext('2d');context.drawImage(image,0,0);
    return context.getImageData(0,0,width,height).data;
  }
  const [a,b]=await Promise.all([pixels(expected),pixels(actual)]);
  return comparePixels(a,b,width,selected);
}
await withTarget(async({send,evaluate,waitFor,exceptions})=>{
  await send('Network.enable');await send('Network.setBlockedURLs',{urls:['https://*']});
  await send('Page.navigate',{url:process.env.SHOWCASE_URL??'http://127.0.0.1:8220'});
  await waitFor('document.querySelector("#side-nav-item-basic a svg")');
  await send('Page.bringToFront');
  await send('Emulation.setFocusEmulationEnabled',{enabled:true});
  await evaluate('window.scrollTo(0,0)');
  for(const kind of ['Basic','Showcase'])for(const scheme of ['light','dark'])for(const state of ['rest','hover','focus']){
    await send('Emulation.setEmulatedMedia',{features:[{name:'prefers-color-scheme',value:scheme},{name:'prefers-reduced-motion',value:'reduce'}]});
    async function capture(html){
      await send('Input.dispatchMouseEvent',{type:'mouseMoved',x:0,y:0});
      const args=[html,`#side-nav-item-${kind.toLowerCase()} nav`,scheme,state,clip].map(JSON.stringify).join(',');
      const result=await evaluate(`(${mount})(${args})`);
      if(state==='hover')await send('Input.dispatchMouseEvent',{type:'mouseMoved',...result.point});
      if(state === 'focus'){
        await send('Input.dispatchKeyEvent',{type:'keyDown',key:'Tab',code:'Tab',windowsVirtualKeyCode:9});
        await send('Input.dispatchKeyEvent',{type:'keyUp',key:'Tab',code:'Tab',windowsVirtualKeyCode:9});
      }
      const flags=await evaluate(`(() => { const stage=document.getElementById('side-nav-item-capture'); const root=stage.shadowRoot??stage; const target=root.querySelector('[data-capture-target]'); return {hover:target.matches(':hover'),focus:target.matches(':focus-visible')}; })()`);
      assert.equal(flags.hover,state==='hover');assert.equal(flags.focus,state==='focus');
      await evaluate('new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)))');
      const scroll=await evaluate('({x:scrollX,y:scrollY})');
      const {data}=await send('Page.captureScreenshot',{format:'png',fromSurface:true,clip:{...clip,x:clip.x+scroll.x,y:clip.y+scroll.y}});
      return {data,...result};
    }
    const expected=await capture(sourceFrame(kind)),actual=await capture(null);
    const selected=expected.metrics.find(row=>row.isSelected);
    assert.ok(selected,'allowance is restricted to the selected source row');
    const selectedEdge={box:selected.box,radius:parseFloat(selected.style.borderRadius)};
    assert.equal(selectedEdge.radius,8,'pinned source corner radius');
    const diff=await evaluate(`(${compare})(${JSON.stringify(expected.data)},${JSON.stringify(actual.data)},${clip.width},${clip.height},${JSON.stringify(selectedEdge)},${comparePixels})`);
    if(process.env.SIDE_NAV_ITEM_EVIDENCE){
      const dir=process.env.SIDE_NAV_ITEM_EVIDENCE;mkdirSync(dir,{recursive:true});const name=`${kind}-${scheme}-${state}`;
      for(const [label,frame]of Object.entries({expected,actual}))writeFileSync(`${dir}/${name}-${label}.png`,Buffer.from(frame.data,'base64'));
      writeFileSync(`${dir}/${name}.json`,JSON.stringify({diff,expected:expected.metrics,actual:actual.metrics},null,2));
    }
    assert.ok(diff.painted>clip.width,'nonblank source frame');
    assert.deepEqual(actual.metrics,expected.metrics,`${kind}/${scheme}/${state}: complete named rows`);
    assert.equal(diff.changed,0,`${kind}/${scheme}/${state}: ${JSON.stringify(diff.first)}`);
    assert.ok(diff.cornerPixels<=2,'approved two-pixel cap');
    console.log(`SideNavItem ${kind} ${scheme} ${state}: complete-frame match (${diff.cornerPixels} approved corner pixels)`);
  }
  assert.deepEqual(exceptions,[]);
});
