import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';
import {installLightboxMotionHelpers} from './lightbox_motion_helpers.mjs';

const url=process.env.SHOWCASE_URL??'http://127.0.0.1:8297';
const near=(actual,expected,message)=>assert.ok(Math.abs(actual-expected)<.01,`${message}: ${actual} vs ${expected}`);
for(const [isReduced,tempo] of [[false,1],[true,2]]){
 await withTarget(async({send,evaluate,waitFor,exceptions})=>{
  await installLightboxMotionHelpers(send);
  await send('Network.enable');await send('Network.setBlockedURLs',{urls:['https://*']});
  await send('Emulation.setTouchEmulationEnabled',{enabled:true,maxTouchPoints:1});
  await send('Emulation.setEmulatedMedia',{features:[{name:'prefers-reduced-motion',value:isReduced?'reduce':'no-preference'}]});
  await send('Page.navigate',{url});await send('Page.bringToFront');
  await send('Emulation.setFocusEmulationEnabled',{enabled:true});
  await waitFor("document.visibilityState==='visible' && document.hasFocus()");
  await waitFor("document.querySelector('#lightbox-zoom-thumbnail button')");
  await evaluate("document.querySelector('#lightbox-zoom-thumbnail button').click()");
  await waitFor("document.querySelector('#lightbox-examples dialog:modal img')?.naturalWidth > 0");
  await evaluate(`(() => {
   window.photo=document.querySelector('#lightbox-examples dialog:modal img');
   window.surface=photo.closest('.astryx-lightbox__stage');
   surface.style.setProperty('--_astryx-motion-tempo','${tempo}');surface.focus();
   window.panEvents=[];surface.addEventListener('pointerdown',e=>panEvents.push([e.clientX,e.timeStamp]));
   surface.addEventListener('pointermove',e=>panEvents.push([e.clientX,e.timeStamp]));
  })()`);
  await send('Input.dispatchKeyEvent',{type:'keyDown',key:'Enter',code:'Enter',windowsVirtualKeyCode:13,text:'\r'});
  await send('Input.dispatchKeyEvent',{type:'keyUp',key:'Enter',code:'Enter',windowsVirtualKeyCode:13});
  await evaluate('lightboxSettled(photo)');
  assert.equal(await evaluate('lightboxPose(photo).a'),2);
  const at=await evaluate('(()=>{const r=surface.getBoundingClientRect();return {x:r.x+r.width/2,y:r.y+r.height/2};})()');
  const time=Date.now()/1000;
  await send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{...at,id:1}],timestamp:time});
  await send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[{...at,x:at.x+12,id:1}],timestamp:time+.04});
  await waitFor('lightboxPose(photo).e > 10');
  await send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[{...at,x:at.x+20,id:1}],timestamp:time+.08});
  await waitFor('lightboxPose(photo).e > 18');
  const release=await evaluate(`(()=>{
   let velocity=0;for(let i=1;i<panEvents.length;i++)velocity=.65*Math.max(-3,Math.min(3,(panEvents[i][0]-panEvents[i-1][0])/Math.max(1,panEvents[i][1]-panEvents[i-1][1])))+.35*velocity;
   return {x:lightboxPose(photo).e,velocity:velocity*1000,width:parseFloat(getComputedStyle(photo).width)};
  })()`);
  await send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[],timestamp:time+.12});
  await waitFor("photo.getAnimations().some(a=>a.effect.getKeyframes().some(frame=>'translate' in frame))");
  const native=await evaluate(`(()=>{
   const animation=photo.getAnimations().find(a=>a.effect.getKeyframes().some(frame=>'translate' in frame));
   const frames=animation.effect.getKeyframes(),last=frames.at(-1);
   return {isNative:animation instanceof Animation,end:parseFloat(last.translate)+parseFloat(getComputedStyle(photo).width)/2,opacity:getComputedStyle(photo).opacity};
  })()`);
  assert.equal(native.isNative,true,'the photo owns a browser animation, not a stage frame loop');
  assert.equal(native.opacity,'1','coasting remains visible under reduced motion');
  const projected=Math.max(-release.width/2,Math.min(release.width/2,release.x+release.velocity/(-1000*Math.log(.998))));
  near(native.end,projected,'native keyframes end at the clamped analytic projection');
  await evaluate('lightboxSettled(photo)');
  near(await evaluate('lightboxPose(photo).e'),projected,'the photo lands on the projected rest');
  assert.equal(await evaluate('lightboxPose(photo).a'),2,'coasting does not change zoom');

  // Release outward at an edge: the native curve overshoots and returns there.
  const edgeTime=Date.now()/1000;
  await send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{...at,id:1}],timestamp:edgeTime});
  await send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[{...at,x:at.x+400,id:1}],timestamp:edgeTime+.016});
  await waitFor(`lightboxPose(photo).e > ${projected+1}`);
  const edge=await evaluate('lightboxPose(photo).e');
  await send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[],timestamp:edgeTime+.032});
  await waitFor("photo.getAnimations().some(a=>a.effect.getKeyframes().some(frame=>'translate' in frame))");
  const bounce=await evaluate(`(()=>{
   const frames=photo.getAnimations().find(a=>a.effect.getKeyframes().some(f=>'translate' in f)).effect.getKeyframes();
   const centre=parseFloat(getComputedStyle(photo).width)/2;
   const positions=frames.map(frame=>parseFloat(frame.translate)+centre);
   return {max:Math.max(...positions),end:positions.at(-1),hasOpacity:photo.getAnimations().some(a=>a.effect.getKeyframes().some(f=>'opacity' in f))};
  })()`);
  assert.ok(bounce.max>edge+1,'native coast retains an edge bounce');
  near(bounce.end,edge,'edge spring ends at the bound');
  assert.equal(bounce.hasOpacity,false,'edge momentum is not replaced by a reduced-motion fade');
  await evaluate('lightboxSettled(photo)');
  near(await evaluate('lightboxPose(photo).e'),edge,'edge bounce lands back on its rest');

  // A fresh pan catches the photo; lifting without a new drag must not zoom it.
  const t=Date.now()/1000;
  await send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{...at,id:1}],timestamp:t});
  await send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[{...at,x:at.x-20,id:1}],timestamp:t+.02});
  await send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[],timestamp:t+.04});
  await waitFor('photo.getAnimations().length>0');
  await send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{...at,id:1}]});
  const caught=await evaluate('lightboxPose(photo).e');
  await send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});
  await evaluate('new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)))');
  near(await evaluate('lightboxPose(photo).e'),caught,'a new contact catches compositor momentum');
  assert.equal(await evaluate('lightboxPose(photo).a'),2,'catching does not toggle zoom');
  assert.equal(await evaluate('photo.getAnimations().length'),0,'catching releases the native effect');
  // Catch an interrupted zoom-out at its presented size, not its old target.
  await evaluate('surface.focus()');
  await send('Input.dispatchKeyEvent',{type:'keyDown',key:'0',code:'Digit0',windowsVirtualKeyCode:48});
  await send('Input.dispatchKeyEvent',{type:'keyUp',key:'0',code:'Digit0',windowsVirtualKeyCode:48});
  await waitFor('photo.getAnimations().length>0');
  await evaluate('photo.getAnimations().forEach(animation=>{animation.pause();animation.currentTime=20;})');
  await send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{...at,id:1}]});
  const caughtZoom=await evaluate('lightboxPose(photo).a');
  assert.ok(caughtZoom>1.001,'the catch freezes an enlarged photo');
  assert.equal(await evaluate("surface.getAttribute('aria-pressed')"),'true','zoom state follows the frozen presentation');
  await send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});
  await evaluate('lightboxSettled(photo)');
  near(await evaluate('lightboxPose(photo).a'),caughtZoom,'undragged catch release retains valid zoom');

  // A keyboard settle started during a pan cannot keep scaling after its coast.
  const overlapTime=Date.now()/1000;
  await send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{...at,id:1}],timestamp:overlapTime});
  await send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[{...at,x:at.x-12,id:1}],timestamp:overlapTime+.02});
  await send('Input.dispatchKeyEvent',{type:'keyDown',key:'0',code:'Digit0',windowsVirtualKeyCode:48});
  await send('Input.dispatchKeyEvent',{type:'keyUp',key:'0',code:'Digit0',windowsVirtualKeyCode:48});
  await waitFor('photo.getAnimations().length>0');
  await evaluate('photo.getAnimations().forEach(animation=>{animation.pause();animation.currentTime=20;})');
  await send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[],timestamp:overlapTime+.04});
  const coastScale=await evaluate('lightboxPose(photo).a');
  assert.equal(await evaluate("photo.getAnimations().some(animation=>animation.effect.getKeyframes().some(frame=>'scale' in frame))"),false,'coast takes over the complete previous presentation');
  await evaluate('lightboxSettled(photo)');
  near(await evaluate('lightboxPose(photo).a'),coastScale,'superseded scale tracks cannot advance during the coast');

  // A small photo does not turn its empty fitted surroundings into hit targets.
  await evaluate('surface.focus()');
  await send('Input.dispatchKeyEvent',{type:'keyDown',key:'0',code:'Digit0',windowsVirtualKeyCode:48});
  await send('Input.dispatchKeyEvent',{type:'keyUp',key:'0',code:'Digit0',windowsVirtualKeyCode:48});
  await evaluate('lightboxSettled(photo)');
  await evaluate(`photo.src='data:image/svg+xml,'+encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40"><rect width="40" height="40" fill="blue"/></svg>')`);
  await waitFor('photo.naturalWidth===40 && photo.clientWidth===40');
  await send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{x:at.x+100,y:at.y,id:1}]});
  await send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});
  await waitFor("!document.querySelector('#lightbox-examples dialog:modal')");
  assert.equal(await evaluate('photo.getAnimations().length'),0,'unmount releases photo effects');
  assert.ok(await evaluate("['','none','0px','0px 0px'].includes(photo.style.translate)"),'outgoing photo has no retained inline travel');
  assert.ok(await evaluate("['','none','1','1 1'].includes(photo.style.scale)"),'outgoing photo has no retained inline zoom');
  assert.equal(await evaluate("surface.hasAttribute('aria-pressed') || surface.hasAttribute('data-zoomed')"),false,'teardown clears owned zoom attributes');
  assert.deepEqual(exceptions,[]);
 });
}
console.log('Lightbox coast: native analytic projection, reduced-motion momentum, tempo, catch and unmount cleanup');
