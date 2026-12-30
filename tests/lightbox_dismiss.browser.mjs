import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {withTarget} from './card_metrics.mjs';
import {installLightboxMotionHelpers} from './lightbox_motion_helpers.mjs';

// Read the compositor padding as metadata; all motion below executes real Rust WASM.
const presentation=readFileSync(new URL('../src/motion/presentation.rs',import.meta.url),'utf8');
const endHoldMatch=presentation.match(/const END_HOLD_MS: f64 = ([\d_]+(?:\.\d+)?)/);
assert.ok(endHoldMatch,'native end-hold metadata');
const endHoldMs=Number(endHoldMatch[1].replaceAll('_',''));

await withTarget(async({send,evaluate,waitFor,pause,exceptions})=>{
 await installLightboxMotionHelpers(send);
 await send('Network.enable');await send('Network.setBlockedURLs',{urls:['https://*']});
 await send('Emulation.setDeviceMetricsOverride',{width:760,height:640,deviceScaleFactor:1,mobile:false});
 await send('Page.navigate',{url:process.env.SHOWCASE_URL??'http://127.0.0.1:8297'});await send('Page.bringToFront');
 await send('Emulation.setFocusEmulationEnabled',{enabled:true});
 await waitFor('document.hasFocus() && document.getElementById("lightbox-trigger")');
 await send('Emulation.setTouchEmulationEnabled',{enabled:true,maxTouchPoints:1});
 const panel="document.querySelector('#lightbox-examples dialog:modal')";
 const image=`${panel}?.querySelector('img')`,stage=`${panel}?.querySelector('.astryx-lightbox__stage')`;
 const requests="Number(document.getElementById('lightbox-close-requests').textContent)";
 await evaluate(`window.dismissSamples=[];for(const type of ['pointerdown','pointermove','pointerup'])document.addEventListener(type,event=>{
  if(type==='pointerdown')window.dismissSamples=[];
  if(type==='pointermove'&&!event.buttons)return;
  const history=type==='pointermove'&&typeof event.getCoalescedEvents==='function'?event.getCoalescedEvents().slice(0,-1):[];
  for(const sample of [...history,event])window.dismissSamples.push({x:sample.clientX,y:sample.clientY,time:sample.timeStamp});
 },true);`);
 const open=async(id='lightbox-trigger')=>{
  await evaluate(`document.getElementById('${id}').focus();document.getElementById('${id}').click();true`);
  await waitFor(`${panel} && ${image}?.naturalWidth>0`);
  await waitFor(`${panel}.getAnimations().every(animation=>['finished','idle'].includes(animation.playState))`);
  await evaluate(`window.dismissPhoto=${image};window.dismissStage=${stage};lightboxSettled(dismissPhoto)`);
 };
 const close=async()=>{await evaluate(`${panel}.querySelector('button').click();true`);await waitFor(`!${panel}`);};
 const begin=async(travel,{step=.16}={})=>{
  const at=await evaluate(`(()=>{const r=dismissPhoto.getBoundingClientRect();return{x:r.x+r.width/2,y:r.y+r.height/2};})()`);
  const time=Date.now()/1000;
  const touch=delta=>({x:at.x,y:at.y+delta,id:1,radiusX:1,radiusY:1,force:1});
  await send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[touch(0)],timestamp:time});
  await send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[touch(travel/2)],timestamp:time+step});
  await send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[touch(travel)],timestamp:time+step*2});
  await waitFor('dismissStage.hasAttribute("data-zoom-dismissing")');
  await waitFor(`Math.abs(lightboxPose(dismissPhoto).m42-${travel})<.02`);
  const drawn=await evaluate(`(()=>{const r=dismissStage.getBoundingClientRect(),css=getComputedStyle(dismissPhoto);return{y:lightboxPose(dismissPhoto).m42,stageTop:r.top+dismissStage.clientTop,stageHeight:r.height,height:parseFloat(css.height),viewport:innerHeight};})()`);
  assert.ok(Math.abs(drawn.y-travel)<.02,`direct dismissal tracking retains the finger position: ${JSON.stringify({travel,drawn,actual:await evaluate('({alt:dismissPhoto.alt,trace:window.dismissSamples,marker:dismissStage.outerHTML.slice(0,350)})')})}`);
  assert.equal(await evaluate('getComputedStyle(dismissStage).overflow'),'visible','the moving photo may leave a short stage');
  return{time,step,drawn,at};
 };
 const end=async(start,{gap=.02,type='touchEnd'}={})=>send('Input.dispatchTouchEvent',{type,touchPoints:[],timestamp:start.time+start.step*2+gap});
 const motion=async(property='translate')=>evaluate(`new Promise(resolve=>{let count=0;const check=()=>{
  const animation=dismissPhoto.getAnimations().find(animation=>animation.effect.getKeyframes().some(frame=>'${property}'in frame));
  if(animation){
   const effectDuration=animation.effect.getTiming().duration,frames=animation.effect.getKeyframes(),last=frames.at(-1),movingEnd=frames.at(-2);
   const hasEndHold=movingEnd&&movingEnd.computedOffset<1&&last.translate===movingEnd.translate&&last.opacity===movingEnd.opacity;
   const duration=hasEndHold?effectDuration-${endHoldMs}:effectDuration;
   if(hasEndHold&&Math.abs(movingEnd.computedOffset*effectDuration-duration)>1e-6)throw Error('Observed native end hold disagrees with its source metadata');
   resolve({duration,effectDuration,frames,samples:window.dismissSamples,opacity:getComputedStyle(dismissPhoto).opacity});return;
  }
  if(!dismissPhoto.isConnected||++count>90){resolve(null);return;}requestAnimationFrame(check);
 };check();})`);
 const y=frame=>Number.parseFloat(frame.translate.trim().split(/\s+/)[1]??'0');
 const velocity=samples=>{
  const moved=[];let moves=0,newest=-Infinity;
  for(const sample of samples){
   if(sample.time<newest)continue;newest=sample.time;
   const last=moved.at(-1);
   if(last&&last.x===sample.x&&last.y===sample.y)continue;
   if(last&&last.time===sample.time)moved[moved.length-1]=sample;
   else{moved.push(sample);if(last)moves++;}
   if(moved.length>3)moved.shift();
  }
  if(moves<2||newest-moved.at(-1).time>40)return 0;
  const speed=(a,b)=>(b.y-a.y)/(b.time-a.time)*1000;
  return moved.length===3?.8*speed(moved[0],moved[1])+.2*speed(moved[1],moved[2]):speed(moved[0],moved[1]);
 };
 const curve=(data,from,to,omega,label)=>{
  assert.ok(data,`${label}: actual Rust motion owns native keyframes`);
  assert.ok(data.frames.length>2,`${label}: native sampled spring`);
  const frame=data.frames[1],t=frame.computedOffset*data.effectDuration/1000,v=velocity(data.samples);
  const expected=to+((from-to)+(v+omega*(from-to))*t)*Math.exp(-omega*t);
  assert.ok(Math.abs(y(frame)-expected)<.005,`${label}: measured release velocity enters the source spring`);
  assert.ok(Math.abs(y(data.frames[0])-from)<.005,`${label}: starts at the drawn release`);
  assert.ok(Math.abs(y(data.frames.at(-1))-to)<.005,`${label}: lands at the source endpoint`);
 };

 // A return is not an exit and cannot request closure.
 await open();let drag=await begin(45);await end(drag);
 let played=await motion();curve(played,45,0,2*Math.PI/.5,'return');
 assert.ok(await evaluate(`${panel}!==null`));
 const mouseAt=await evaluate('(()=>{const r=dismissPhoto.getBoundingClientRect();return{x:r.x+r.width/2,y:r.y+r.height/2};})()');
 assert.ok(await evaluate('dismissPhoto.getAnimations().length>0'),'exercise a mouse click before the touch return completes');
 await send('Input.dispatchMouseEvent',{type:'mousePressed',...mouseAt,button:'left',buttons:1,clickCount:1});
 await send('Input.dispatchMouseEvent',{type:'mouseReleased',...mouseAt,button:'left',buttons:0,clickCount:1});
 await evaluate('lightboxSettled(dismissPhoto)');
 assert.equal(await evaluate('lightboxPose(dismissPhoto).isIdentity'),true);
 assert.equal(await evaluate('dismissStage.hasAttribute("data-zoom-dismissing")'),false);
 assert.equal(await evaluate('getComputedStyle(dismissStage).overflow'),'hidden');
 await close();

 // The screen bottom, not merely the stage bottom, is the departure target.
 await open();await evaluate("dismissStage.style.height='180px';dismissStage.style.maxHeight='180px';true");
 await evaluate('new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)))');
 await evaluate("dismissStage.style.transform='translateY(-45px)';true");
 drag=await begin(125);await end(drag);played=await motion();
 const destination=Math.max(drag.drawn.y,Math.max(drag.drawn.viewport-drag.drawn.stageTop,drag.drawn.stageHeight)-(drag.drawn.stageHeight-drag.drawn.height)/2)+1;
 curve(played,125,destination,30.3,'exit');
 assert.ok(drag.drawn.stageTop+(drag.drawn.stageHeight-drag.drawn.height)/2+destination>drag.drawn.viewport,'short-stage exit clears the actual screen');
 assert.ok(await evaluate(`${panel}!==null`),'the caller is not asked to close at pointerup');
 await waitFor(`!${panel}`);
 assert.equal(await evaluate('dismissPhoto.getAnimations().length'),0,'completed exit releases native effects');
 assert.equal(await evaluate('dismissStage.hasAttribute("data-zoom-dismissing")'),false,'teardown removes its stage marker');

 // A caller may refuse. Its answered render restores the photo without another close request.
 await open('lightbox-controlled-open');const beforeRefusal=await evaluate(requests);
 drag=await begin(125);await end(drag);played=await motion();assert.ok(played);
 assert.equal(await evaluate(requests),beforeRefusal,'controlled close request waits for native completion');
 await evaluate("document.getElementById('lightbox-ownership-toggle-zoom').click();true");
 await waitFor("dismissStage.dataset.zoom==='true'");
 await waitFor(`${requests}===${beforeRefusal+1}`);
 await waitFor('!dismissStage.hasAttribute("data-zoom-dismissing")');
 assert.ok(await evaluate(`${panel}!==null`),'the caller retains open-state authority');
 assert.equal(await evaluate('lightboxPose(dismissPhoto).isIdentity'),true,'refused dismissal restores fitted identity');
 assert.equal(await evaluate('getComputedStyle(dismissPhoto).opacity'),'1');
 await pause(100);assert.equal(await evaluate(requests),beforeRefusal+1,'one completed exit produces one request');

 // Replacing the item while the old photo is leaving invalidates its completion.
 await evaluate(`${panel}.querySelector('.astryx-lightbox__navigation button:last-child').click();true`);
 drag=await begin(125);await end(drag);played=await motion();assert.ok(played);
 await evaluate("window.outgoingDismissPhoto=dismissPhoto;document.getElementById('lightbox-accept-index').click();true");
 await waitFor(`${image}?.alt==='Ownership coast' && ${image}.naturalWidth>0`);
 await pause(played.duration+60);
 assert.equal(await evaluate(requests),beforeRefusal+1,'superseded exit cannot close a replacement');
 assert.equal(await evaluate('outgoingDismissPhoto.getAnimations().length'),0);
 assert.equal(await evaluate(`${stage}.hasAttribute('data-zoom-dismissing')`),false);
 assert.equal(await evaluate(`lightboxPose(${image}).isIdentity`),true);
 await evaluate("document.getElementById('lightbox-accept-close').click();true");await waitFor(`!${panel}`);

 // A replacement microtask can precede the close task while its observer follows it.
 await open('lightbox-controlled-open');const beforeRace=await evaluate(requests);
 drag=await begin(125);await end(drag);played=await motion();assert.ok(played);
 await evaluate(`(()=>{
  const queue=window.queueMicrotask.bind(window);window.__dismissReplacementInjected=false;window.__dismissReplacementObserved=false;
  const observer=new MutationObserver(()=>window.__dismissReplacementObserved=true);observer.observe(dismissStage,{childList:true});
  window.queueMicrotask=callback=>{
   if(dismissStage.hasAttribute('data-zoom-dismissing')&&dismissPhoto.isConnected&&dismissPhoto.getBoundingClientRect().top>innerHeight&&dismissPhoto.getAnimations().length===0){
    window.queueMicrotask=queue;
    queue(()=>{dismissPhoto.replaceWith(dismissPhoto.cloneNode(true));window.__dismissReplacementInjected=true;});
    queue(()=>{window.__dismissObservedBeforeCallback=window.__dismissReplacementObserved;callback();observer.disconnect();});
   }else queue(callback);
  };
 })()`);
 await waitFor('window.__dismissReplacementInjected');
 await pause(100);
 assert.equal(await evaluate('window.__dismissObservedBeforeCallback'),false,'the completion check runs before the replacement observer');
 assert.equal(await evaluate(requests),beforeRace,'queued outgoing completion checks the actual replacement, not only its stale generation');
 assert.equal(await evaluate(`${stage}.hasAttribute('data-zoom-dismissing')`),false);
 assert.equal(await evaluate(`lightboxPose(${image}).isIdentity`),true);
 await evaluate("document.getElementById('lightbox-accept-close').click();true");await waitFor(`!${panel}`);

 // Removal during the exit releases its effects, marker, and queued close action.
 await open('lightbox-controlled-open');const beforeRemoval=await evaluate(requests);
 drag=await begin(125);await end(drag);played=await motion();assert.ok(played);
 await evaluate("document.getElementById('lightbox-accept-close').click();true");await waitFor(`!${panel}`);
 assert.equal(await evaluate('dismissPhoto.getAnimations().length'),0);
 assert.equal(await evaluate('dismissStage.hasAttribute("data-zoom-dismissing")'),false);
 assert.ok(await evaluate("['','none','0px','0px 0px'].includes(dismissPhoto.style.translate)"));
 assert.ok(await evaluate("['','none','1','1 1'].includes(dismissPhoto.style.scale)"));
 await pause(played.duration+60);assert.equal(await evaluate(requests),beforeRemoval,'unmounted exit cannot issue its close request');

 // A cancelled dismissal returns even when it had crossed the commit threshold.
 await open();drag=await begin(125);await end(drag,{type:'touchCancel'});played=await motion();
 assert.ok(played,'cancelled drag owns a native return');
 await evaluate('lightboxSettled(dismissPhoto)');
 assert.ok(await evaluate(`${panel}!==null`));assert.equal(await evaluate('lightboxPose(dismissPhoto).isIdentity'),true);
 assert.equal(await evaluate('dismissStage.hasAttribute("data-zoom-dismissing")'),false);await close();

 // Scoped tempo applies to the settle return; a still lift contributes zero velocity.
 const clocks=[];
 for(const tempo of [1,2]){
  await open();await evaluate(`dismissStage.style.setProperty('--_astryx-motion-tempo','${tempo}');true`);
  drag=await begin(45);await end(drag,{gap:.1});played=await motion();
  curve(played,45,0,2*Math.PI/(.5*tempo),`return tempo ${tempo}`);clocks.push(played.duration);
  await evaluate('lightboxSettled(dismissPhoto)');await close();
 }
 assert.ok(Math.abs(clocks[1]/clocks[0]-2)<1e-9,`tempo scales the stationary return clock: ${JSON.stringify(clocks)}`);

 // Under coarse reduced motion, an exit fades without visible travel before closure.
 await send('Emulation.setEmulatedMedia',{features:[{name:'prefers-reduced-motion',value:'reduce'}]});
 await open();drag=await begin(125);await end(drag);played=await motion('opacity');
 assert.ok(played,'touch reduced-motion exit owns a native opacity effect');
 assert.ok(played.duration>0&&played.duration<=200,`exit fade remains bounded: ${JSON.stringify({duration:played.duration,effectDuration:played.effectDuration,tempo:await evaluate("getComputedStyle(dismissPhoto).getPropertyValue('--_astryx-motion-tempo')")})}`);
 assert.equal(Number(played.frames.at(-1).opacity),0,'exit fades out, not out-and-back');
 assert.ok(Math.abs(await evaluate('lightboxPose(dismissPhoto).m42')-125)<.02,'visible reduced exit holds its spatial release');
 await waitFor(`!${panel}`);
 assert.deepEqual(exceptions,[]);
});
console.log('Lightbox dismissal: velocity-preserving native exit/return, completion/refusal, retarget/drop cancellation, tempo and reduced exit');
