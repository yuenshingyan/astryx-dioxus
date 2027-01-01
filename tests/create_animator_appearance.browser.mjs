// Complete original recipe comparison, not a docsite screenshot or a replayed engine.
// Both callers use the same surface backdrop and viewport position. Position
// alignment is test-only: fractional raster phases must match at zero tolerance.
import assert from 'node:assert/strict';
import {readFileSync, mkdirSync, writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {createHash} from 'node:crypto';
import {withTarget} from './card_metrics.mjs';
import {decodePng} from './fixtures/use-press-feedback-closure/compare-png.mjs';
const referenceRoot=new URL('./fixtures/animator-factory/original/',import.meta.url);
const provenance=JSON.parse(readFileSync(new URL('provenance.json',referenceRoot),'utf8'));
assert.equal(provenance.source_commit,'476a3153417dbf75c565f7df05b0784e94ddd59e');
const previewUrl=process.env.SHOWCASE_URL??process.env.CREATE_ANIMATOR_URL;
assert.ok(previewUrl,'SHOWCASE_URL or CREATE_ANIMATOR_URL is required');
const budget=setTimeout(()=>{throw Error('Animator appearance exceeded75s');},75_000);
try{await withTarget(async({send,evaluate,waitFor,exceptions})=>{
 await send('Page.bringToFront');
 // Local debug builds reuse asset URLs. Verify the current Rust binary,
 // not a previous build retained in the shared browser's HTTP cache.
 await send('Network.enable');
 await send('Network.setCacheDisabled',{cacheDisabled:true});
 await send('Emulation.setDeviceMetricsOverride',{width:1440,height:900,deviceScaleFactor:1,mobile:false});
 await send('Emulation.setTouchEmulationEnabled',{enabled:false});
 await send('Emulation.setEmulatedMedia',{features:[{name:'prefers-reduced-motion',value:'no-preference'}]});
 await send('Page.navigate',{url:previewUrl});
 await waitFor('!!document.querySelector(\'#factory-table [role="img"]\')');
 await evaluate('document.fonts.ready.then(()=>true)');
 await evaluate('document.getElementById("factory-deck-stage").scrollIntoView({block:"center"});true');
 await evaluate(`(()=>{
  const cancel=Animation.prototype.cancel;
  window.__factoryRetirements=[];
  Animation.prototype.cancel=function(){
   const effect=this.effect,card=effect?.target;
   if(card?.closest?.('#factory-table')){
    const frames=effect.getKeyframes(),end=frames.at(-2);
    const duration=effect.getTiming().duration;
    if(end&&typeof duration==='number'&&this.currentTime>=end.computedOffset*duration){
     for(const property of ['translate','scale','rotate','opacity'])if(property in end){
      const identity={translate:'0px',scale:'1',rotate:'0deg'}[property];
      const inline=card.style[property];
      window.__factoryRetirements.push({property,inline:inline==='none'?identity:inline,target:frames.at(-1)[property]});
     }
    }
   }
   return cancel.call(this);
  };
 })()`);
 const records=[];
 const stablePaint=name=>evaluate(`(async()=>{
  const deadline=performance.now()+30000;
  let previous='',stable=0;
  while(stable<2){
   const card=document.querySelector('#factory-table [role="img"]');
   const style=card&&getComputedStyle(card);
   const signature=card&&JSON.stringify({box:card.getBoundingClientRect().toJSON(),transform:style.transform,translate:style.translate,scale:style.scale,opacity:style.opacity,willChange:style.willChange});
   const ready=card?.getAttribute('aria-label')===${JSON.stringify(name)}&&card.getAnimations().length===0;
   stable=ready&&signature===previous?stable+1:0;
   previous=signature;
   if(performance.now()>deadline)throw Error('Animator paint did not settle within 30 seconds');
   await new Promise(requestAnimationFrame);
  }
 })()`);
 for(const mode of ['light','dark']){
  await evaluate(`document.getElementById('factory-deck-stage').style.colorScheme=${JSON.stringify(mode)};document.activeElement?.blur();true`);
  for(let index=0;index<4;index++){
   const reference=provenance.captures.find(row=>row.mode===mode&&row.index===index);
   const expected=JSON.parse(readFileSync(new URL(reference.metadata,referenceRoot),'utf8'));
   await waitFor(`(()=>{const c=document.querySelector('#factory-table [role="img"]');return c?.getAttribute('aria-label')===${JSON.stringify(reference.name)}&&c.getAnimations().length===0;})()`);
   // Keep caller placement stable across the source recipe's interactions.
   if(mode==='light'&&index===0)await evaluate(`(()=>{
    const wrapper=document.getElementById('factory-deck-wrapper'),parent=wrapper.parentElement;
    parent.style.width=getComputedStyle(parent).width;
    parent.style.position='fixed';parent.style.left='0px';parent.style.top='0px';
    const rect=wrapper.getBoundingClientRect();
    parent.style.left=(761.1875-rect.x)+'px';parent.style.top=(314-rect.y)+'px';
    window.scrollTo(0,0);
    return true;
   })()`);
   await stablePaint(reference.name);
   const retirements=await evaluate('window.__factoryRetirements');
   if(index>0)assert.ok(retirements.length>0,'observe real completed native effects');
   for(const retirement of retirements)assert.equal(retirement.inline,retirement.target,`write final inline ${retirement.property} before native retirement`);
   const actual=await evaluate(`(()=>{const w=document.getElementById('factory-deck-wrapper'),c=w.querySelector('[role="img"]'),b=w.querySelector('button');const s=getComputedStyle(c);return{wrapper:w.getBoundingClientRect().toJSON(),card:c.getBoundingClientRect().toJSON(),button:b.getBoundingClientRect().toJSON(),styles:Object.fromEntries(['width','height','display','font','backgroundColor','color','colorScheme','boxSizing','borderRadius','boxShadow','padding','gap','border','borderWidth','lineHeight','fontFamily','fontSize','fontWeight','margin','maxWidth','transform','translate','scale','opacity'].map(k=>[k,s[k]])),live:w.querySelector('[aria-live]').textContent,scroll:{x:scrollX,y:scrollY}};})()`);
   assert.deepEqual([actual.wrapper.x,actual.wrapper.y],[761.1875,314],'same caller-provided viewport position as original');
   assert.deepEqual(actual.scroll,{x:0,y:0},'same document and viewport raster origin as original');
   const relative=(box,root)=>({x:box.x-root.x,y:box.y-root.y,width:box.width,height:box.height});
   assert.deepEqual([actual.wrapper.width,actual.wrapper.height],[expected.wrapper.width,expected.wrapper.height],'complete source wrapper geometry');
   assert.deepEqual(relative(actual.card,actual.wrapper),relative(expected.card,expected.wrapper),'card local geometry');
   assert.deepEqual(relative(actual.button,actual.wrapper),relative(expected.button,expected.wrapper),'button local geometry');
   for(const [key,value]of Object.entries(actual.styles))assert.equal(value,expected.styles.card[key],`source card property ${key}`);
   assert.equal(actual.live,expected.live,'original discard status order');
   const clip={x:actual.wrapper.x+actual.scroll.x,y:actual.wrapper.y+actual.scroll.y,width:actual.wrapper.width,height:actual.wrapper.height,scale:1};
   const shot=await send('Page.captureScreenshot',{format:'png',fromSurface:true,clip});
   if(process.env.ANIMATOR_APPEARANCE_EVIDENCE){
    const dir=process.env.ANIMATOR_APPEARANCE_EVIDENCE;mkdirSync(dir,{recursive:true});
    writeFileSync(join(dir,`${mode}-${index}.png`),Buffer.from(shot.data,'base64'));
    writeFileSync(join(dir,`${mode}-${index}.json`),JSON.stringify(actual,null,2));
   }
   const wanted=readFileSync(new URL(reference.png,referenceRoot));
   assert.equal(createHash('sha256').update(wanted).digest('hex'),reference.sha256,'immutable original PNG');
   const got=decodePng(Buffer.from(shot.data,'base64')),want=decodePng(wanted);
   assert.deepEqual([got.width,got.height],[want.width,want.height]);
   let differences=0,first=null;
   for(let i=0;i<got.pixels.length;i++)if(got.pixels[i]!==want.pixels[i]){differences++;first??={pixel:Math.floor(i/4),channel:i%4,actual:got.pixels[i],expected:want.pixels[i]};}
   assert.equal(differences,0,`whole unmasked wrapper paint ${mode}/${index}: ${JSON.stringify(first)}`);
   records.push({mode,name:reference.name,width:got.width,height:got.height,differences});
   await evaluate('document.getElementById("factory-discard").focus({preventScroll:true});true');
   await send('Input.dispatchKeyEvent',{type:'keyDown',key:'Enter',code:'Enter',windowsVirtualKeyCode:13,nativeVirtualKeyCode:13,text:'\r',unmodifiedText:'\r'});
   await send('Input.dispatchKeyEvent',{type:'keyUp',key:'Enter',code:'Enter',windowsVirtualKeyCode:13,nativeVirtualKeyCode:13});
   const next=provenance.captures.find(row=>row.mode===mode&&row.index===(index+1)%4).name;
   await waitFor(`(()=>{const c=document.querySelector('#factory-table [role="img"]');return c.getAttribute('aria-label')===${JSON.stringify(next)}&&c.getAnimations().length===0;})()`);
  }
 }
 if(await evaluate('!!document.getElementById("factory-showcase-toggle")')){
  await evaluate('window.__animatorAppearanceCard=document.querySelector(\'#factory-table [role="img"]\');true');
  const {result:button}=await send('Runtime.evaluate',{expression:'document.getElementById("factory-discard")',objectGroup:'animator-appearance'});
  const before=await send('DOMDebugger.getEventListeners',{objectId:button.objectId});
  assert.equal(before.listeners.filter(listener=>listener.type==='click').length,1,'original recipe owns its native action');
  await evaluate('document.getElementById("factory-showcase-toggle").focus({preventScroll:true});true');
  await send('Input.dispatchKeyEvent',{type:'keyDown',key:'Enter',code:'Enter',windowsVirtualKeyCode:13,nativeVirtualKeyCode:13,text:'\r',unmodifiedText:'\r'});
  await send('Input.dispatchKeyEvent',{type:'keyUp',key:'Enter',code:'Enter',windowsVirtualKeyCode:13,nativeVirtualKeyCode:13});
  await waitFor('!document.getElementById("factory-table")');
  assert.equal(await evaluate('window.__animatorAppearanceCard.getAnimations().length'),0,'Dioxus unmount destroys native motion');
  const after=await send('DOMDebugger.getEventListeners',{objectId:button.objectId});
  assert.equal(after.listeners.filter(listener=>listener.type==='click').length,0,'Dioxus unmount removes the original action listener');
  await send('Input.dispatchKeyEvent',{type:'keyDown',key:'Enter',code:'Enter',windowsVirtualKeyCode:13,nativeVirtualKeyCode:13,text:'\r',unmodifiedText:'\r'});
  await send('Input.dispatchKeyEvent',{type:'keyUp',key:'Enter',code:'Enter',windowsVirtualKeyCode:13,nativeVirtualKeyCode:13});
  await waitFor('(()=>{const c=document.querySelector(\'#factory-table [role="img"]\');return c?.getAttribute("aria-label")==="Ace of spades"&&c.getAnimations().length===0;})()');
  assert.equal(await evaluate('document.querySelector(\'#factory-table [role="img"]\')===window.__animatorAppearanceCard'),false,'fresh source instance on Dioxus remount');
  await evaluate('delete window.__animatorAppearanceCard;true');
  await send('Runtime.releaseObjectGroup',{objectGroup:'animator-appearance'});
 }else{
  await evaluate('window.__animatorFactory.cleanup();true');
  assert.equal(await evaluate('document.getAnimations().length'),0);
 }
 assert.deepEqual(exceptions,[]);
 console.log('Original deployed recipe comparison passed:8 complete unmasked wrappers, exact geometry and RGBA pixels, both schemes/all four faces, original keyboard action and status ordering. '+JSON.stringify(records));
});}finally{clearTimeout(budget);}
