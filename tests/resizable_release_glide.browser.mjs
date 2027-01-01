import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

const url=process.env.RESIZABLE_RELEASE_URL??'http://127.0.0.1:8297';
const cases=[
 {id:'ltr',axis:'x',sign:1,edge:1},
 {id:'rtl',axis:'x',sign:-1,edge:3},
 {id:'reversed',axis:'x',sign:-1,edge:3,isReversed:true},
 {id:'vertical',axis:'y',sign:1,edge:2},
 {id:'vertical-reversed',axis:'y',sign:-1,edge:0,isReversed:true},
 {id:'divider',axis:'x',sign:1,edge:1,hasDivider:true},
 {id:'logical',axis:'x',sign:1,edge:1},
];

await withTarget(async({send,evaluate,waitFor,exceptions})=>{
 await send('Page.addScriptToEvaluateOnNewDocument',{source:`for(const id of ${JSON.stringify(cases.map(value=>value.id))})localStorage.removeItem('astryx-resizable:release-'+id);`});
 await send('Network.enable');await send('Network.setBlockedURLs',{urls:['https://*']});
 await send('Page.navigate',{url});await send('Page.bringToFront');
 await waitFor("document.querySelector('[aria-label=\"ltr release handle\"]')");
 await evaluate(`window.__releaseSamples=[];for(const type of ['pointerdown','pointermove','pointerup'])document.addEventListener(type,event=>{if(type==='pointerdown')window.__releaseSamples=[];if(type!=='pointermove'||event.buttons)window.__releaseSamples.push({type,x:event.clientX,y:event.clientY,time:event.timeStamp});},true);`);
 const pane=id=>`document.getElementById('${id}-pane')`;
 const neighbour=id=>`document.getElementById('${id}-neighbour')`;
 const handle=id=>`document.querySelector('[aria-label="${id} release handle"]')`;
 const value=id=>`Number(document.getElementById('${id}-value').textContent)`;
 const idle=id=>`${pane(id)}.getAnimations().length===0 && ${neighbour(id)}.getAnimations().length===0`;
 const reset=async(id)=>{
  await waitFor(idle(id));
  await evaluate(`document.getElementById('${id}-reset').click();document.getElementById('${id}-row').scrollIntoView({block:'center'});true`);
  await waitFor(`${value(id)}===320`);
  await waitFor(`${handle(id)} && !${handle(id)}.hasAttribute('data-disabled')`);
 };
 const down=async(test,{scale=1,isPill=false}={})=>{
  const at=await evaluate(`(()=>{const r=${handle(test.id)}.querySelector('${isPill?'.astryx-resize-handle-pill':'.astryx-resize-handle-grab'}').getBoundingClientRect();return{x:r.x+r.width/2,y:r.y+r.height/2};})()`);
  await send('Input.dispatchMouseEvent',{type:'mouseMoved',...at});
  const time=Date.now()/1000;
  await send('Input.dispatchMouseEvent',{type:'mousePressed',...at,button:'left',buttons:1,clickCount:1,timestamp:time});
  await waitFor(`${handle(test.id)}.hasAttribute('data-resizing')`);
  return{...at,time,scale,test};
 };
 const move=async(start,delta,seconds)=>{
  const point={x:start.x,y:start.y};point[start.test.axis]+=delta*start.test.sign*start.scale;
  await send('Input.dispatchMouseEvent',{type:'mouseMoved',...point,button:'left',buttons:1,timestamp:start.time+seconds});
 };
 const up=async(start,delta,seconds)=>{
  const point={x:start.x,y:start.y};point[start.test.axis]+=delta*start.test.sign*start.scale;
  await send('Input.dispatchMouseEvent',{type:'mouseReleased',...point,button:'left',buttons:0,clickCount:1,timestamp:start.time+seconds});
 };
 const snapshot=async(test)=>evaluate(`(()=>{
  const pane=${pane(test.id)},neighbour=${neighbour(test.id)};
  const clip=pane.getAnimations().find(animation=>animation.effect.getKeyframes().some(frame=>'clipPath'in frame));
  const glide=neighbour.getAnimations().find(animation=>animation.effect.getKeyframes().some(frame=>'translate'in frame));
  const box=pane.getBoundingClientRect(),css=getComputedStyle(pane);
  return{clip:clip?{start:clip.startTime,duration:clip.effect.getTiming().duration,frames:clip.effect.getKeyframes()}:null,
   glide:glide?{start:glide.startTime,duration:glide.effect.getTiming().duration}:null,
   box:{x:box.x,y:box.y,width:box.width,height:box.height},
   inline:{width:pane.style.width,height:pane.style.height,marginInlineStart:pane.style.marginInlineStart,marginInlineEnd:pane.style.marginInlineEnd,marginBlockStart:pane.style.marginBlockStart,marginBlockEnd:pane.style.marginBlockEnd},
   clipPath:css.clipPath,samples:window.__releaseSamples};
 })()`);
 const insets=text=>{
  const parts=(text.match(/[-+]?(?:\d*\.?\d+)(?:e[-+]?\d+)?/gi)??[]).map(Number);
  if(parts.length===1)return[parts[0],parts[0],parts[0],parts[0]];
  if(parts.length===2)return[parts[0],parts[1],parts[0],parts[1]];
  if(parts.length===3)return[parts[0],parts[1],parts[2],parts[1]];
  assert.equal(parts.length,4,`physical inset rectangle: ${text}`);return parts;
 };
 const released=async(test,{scale=1,step=.16,gap=.02}={})=>{
  await reset(test.id);
  const start=await down(test,{scale});
  await move(start,-35,step);await waitFor(`${value(test.id)}===285`).catch(async error=>{console.log('held failure',await snapshot(test),await evaluate(`({row:document.getElementById('${test.id}-row').getAttribute('style'),handle:${handle(test.id)}.outerHTML,gripWidth:${handle(test.id)}.querySelector('.astryx-resize-handle-grab').getBoundingClientRect().width,gripOffset:${handle(test.id)}.querySelector('.astryx-resize-handle-grab').offsetWidth,value:${value(test.id)}})`));console.log(exceptions);throw error;});
  await move(start,-70,step*2);await waitFor(`${value(test.id)}===250`);
  const held=await snapshot(test);
  assert.ok(Math.abs(held.box[test.axis==='x'?'width':'height']-250*scale)<.02,`${test.id}: pointer tracking is corrected for scale`);
  await up(start,-70,step*2+gap);
  await waitFor(`${value(test.id)}===320`);
  await waitFor(`${pane(test.id)}.getAnimations().some(animation=>animation.effect.getKeyframes().some(frame=>'clipPath'in frame))`);
  const motion=await snapshot(test);
  if(!test.isReversed){
   assert.ok(motion.glide,`${test.id}: displaced content glides with the pane edge`);
   assert.equal(motion.clip.start,motion.glide.start,`${test.id}: one native start clock`);
   assert.equal(motion.clip.duration,motion.glide.duration,`${test.id}: one spring duration`);
  }
  const frames=motion.clip.frames;
  assert.ok(frames.length>2,`${test.id}: spring is sampled into native keyframes`);
  assert.ok(frames.every(frame=>!Object.keys(frame).some(key=>/^(width|height|margin|inlineSize|blockSize)$/.test(key))),'native release does not animate layout dimensions');
  assert.ok(Math.abs(insets(frames[0].clipPath)[test.edge]-70)<.002,`${test.id}: reveal begins at the drawn extent`);
  assert.equal(insets(frames.at(-1).clipPath)[test.edge],0,`${test.id}: reveal lands fully exposed`);
  if(test.hasDivider){
   const clock=await evaluate(`(()=>{const animation=${handle(test.id)}.getAnimations().find(animation=>animation.effect.getKeyframes().some(frame=>'translate'in frame));return animation?{start:animation.startTime,duration:animation.effect.getTiming().duration}:null;})()`);
   assert.ok(clock,'an in-flow divider glides with its pane');assert.equal(clock.start,motion.clip.start);assert.equal(clock.duration,motion.clip.duration);
  }
  return motion;
 };
 const assertVelocity=(test,motion,{scale=1,tempo=1,gap=.02}={})=>{
  const samples=motion.samples.filter(sample=>sample.type!=='pointerup');
  const [a,b,c]=samples.slice(-3);
  const speed=(from,to)=>(to[test.axis]-from[test.axis])/(to.time-from.time)*1000*test.sign/scale;
  const velocity=gap>.04?0:.8*speed(a,b)+.2*speed(b,c);
  const normalized=velocity/70,omega=2*Math.PI/(.5*tempo);
  const frame=motion.clip.frames[1],seconds=frame.computedOffset*motion.clip.duration/1000;
  const expected=70*(1+(omega-normalized)*seconds)*Math.exp(-omega*seconds);
  assert.ok(Math.abs(insets(frame.clipPath)[test.edge]-expected)<.003,`${test.id}: release retains measured velocity in the tempo-resolved settle spring`);
 };
 for(const test of cases){
  const motion=await released(test);
  assertVelocity(test,motion);
  await waitFor(idle(test.id));
  const landed=await snapshot(test);
  assert.equal(landed.box[test.axis==='x'?'width':'height'],320,`${test.id}: final snap`);
  assert.equal(await evaluate(`${pane(test.id)}.style.getPropertyValue('clip-path')`),'',`${test.id}: no owned clip remains`);
 }
 const ltr=cases[0];
 // A caller-imposed CSS constraint is not a moving pane to catch.
 await reset('ltr');await evaluate(`${pane('ltr')}.style.maxWidth='150px';true`);
 const constrained=await down(ltr);
 await move(constrained,-35,.16);await waitFor(`${value('ltr')}===285`);
 await move(constrained,-70,.32);await waitFor(`${value('ltr')}===250`);
 await up(constrained,-70,.34);await waitFor(`${value('ltr')}===320`);await waitFor(idle('ltr'));
 await evaluate(`${pane('ltr')}.style.removeProperty('max-width');true`);
 const still=await released(ltr,{gap:.1});assertVelocity(ltr,still,{gap:.1});
 await waitFor(idle(ltr.id));
 await evaluate(`document.getElementById('ltr-row').style.transformOrigin='0 0';document.getElementById('ltr-row').style.transform='scale(1.5)';true`);
 const scaled=await released(ltr,{scale:1.5});assertVelocity(ltr,scaled,{scale:1.5});
 await waitFor(idle(ltr.id));
 await evaluate(`document.getElementById('ltr-row').style.transform='';document.getElementById('ltr-row').style.setProperty('--_astryx-motion-tempo','2');true`);
 const slow=await released(ltr,{gap:.1});assertVelocity(ltr,slow,{tempo:2,gap:.1});
 assert.ok(Math.abs(slow.clip.duration/still.clip.duration-2)<1e-9,'scoped tempo scales a stationary settle clock');
 await waitFor(idle(ltr.id));
 await evaluate(`document.getElementById('ltr-row').style.removeProperty('--_astryx-motion-tempo');true`);

 // The real shared-realm provider is what GestureHost reads before re-hit-testing.
 // Its no-timestamp path must advance while JavaScript blocks the frame clock.
 await released(ltr);
 const live=await evaluate(`(()=>{
  const registry=globalThis[Symbol.for('astryx.dioxus.shared/motion/presentation/v1')];
  const source=registry.sources.get(document.getElementById('ltr-neighbour'));
  if(!source)throw Error('No real Resizable presented-offset owner');
  source.resolve();const before=source.offset();
  const animation=document.getElementById('ltr-neighbour').getAnimations()[0];
  const end=performance.now()+animation.effect.getTiming().duration+30;
  while(performance.now()<end){}
  const after=source.offset(),atEnd=source.offset(Number(animation.startTime)+animation.effect.getTiming().duration+1);
  return{before,after,atEnd};
 })()`);
 assert.ok(Math.abs(live.before[0])<.2,'resolved hit-test baseline is current');
 assert.ok(Math.abs(live.after[0])>1,'presented delta advances during a blocked frame, including its endpoint');
 assert.ok(Math.abs(live.after[0]-live.atEnd[0])<.002,'implicit live clock agrees with the explicit endpoint before finish dispatch');
 await waitFor(idle('ltr'));

 // A conceal retains its inside box, but its edge margin frees the final layout space.
 await reset('ltr');
 const closing=await down(ltr);
 await move(closing,-145,.16);await waitFor(`${value('ltr')}===175`);
 await move(closing,-290,.32);await waitFor(`${value('ltr')}===80`);
 await up(closing,-290,.42);await waitFor(`${value('ltr')}===0`);
 await waitFor(`${pane('ltr')}.getAnimations().some(animation=>animation.effect.getKeyframes().some(frame=>'clipPath'in frame))`);
 const conceal=await snapshot(ltr);
 assert.equal(conceal.box.width,80,'conceal keeps its old inside width');
 assert.equal(conceal.inline.marginInlineEnd,'-80px','conceal frees committed row space at its content-facing edge');
 assert.ok(conceal.clip && conceal.glide,'conceal owns both pane and displaced content motion');
 assert.equal(conceal.clip.start,conceal.glide.start);
 assert.equal(conceal.clip.duration,conceal.glide.duration);
 // Catch the still-visible closing pane through its live collapsed separator.
 const caught=await down(ltr,{isPill:true});
 await waitFor(`${pane('ltr')}.getAnimations().every(animation=>animation.playState==='paused')`);
 const held=await snapshot(ltr);
 const shown=held.box.width-insets(held.clipPath)[1]-insets(held.clipPath)[3];
 assert.ok(shown>0 && shown<80,'catch freezes a real intermediate drawn extent');
 await up(caught,0,.01);
 if(shown>=40){await waitFor(`${value('ltr')}===160`);}else{assert.equal(await evaluate(value('ltr')),0,'a catch below threshold resumes its closing destination');}
 await waitFor(idle('ltr'));
 const clean=await snapshot(ltr);
 assert.equal(clean.inline.marginInlineEnd,'','caught conceal releases the temporary edge margin');
 assert.equal(await evaluate(`${pane('ltr')}.style.getPropertyValue('overflow')`),'','caught conceal releases inside overflow');

 const close=async()=>{
  await reset('ltr');const start=await down(ltr);
  await move(start,-145,.16);await waitFor(`${value('ltr')}===175`);
  await move(start,-290,.32);await waitFor(`${value('ltr')}===80`);
  await up(start,-290,.42);await waitFor(`${value('ltr')}===0`);
  await waitFor(`${pane('ltr')}.getAnimations().some(animation=>animation.effect.getKeyframes().some(frame=>'clipPath'in frame))`);
 };
 const catchAt=async(wanted)=>{
  const frame=await snapshot(ltr);
  const key=frame.clip.frames.reduce((best,current)=>Math.abs(80-insets(current.clipPath)[1]-wanted)<Math.abs(80-insets(best.clipPath)[1]-wanted)?current:best);
  const elapsed=key.computedOffset*frame.clip.duration;
  await evaluate(`for(const element of [${pane('ltr')},${neighbour('ltr')}])for(const animation of element.getAnimations()){animation.pause();animation.currentTime=${elapsed};}true`);
  const start=await down(ltr,{isPill:true});const held=await snapshot(ltr);
  return{start,shown:held.box.width-insets(held.clipPath)[1]};
 };
 await close();
 const scrub=await catchAt(25),openingDelta=45-scrub.shown;
 await move(scrub.start,openingDelta/2,.16);await move(scrub.start,openingDelta,.32);
 assert.equal(await evaluate(value('ltr')),0,'a held close stays collapsed while the finger is below min, not merely below the lift threshold');
 const scrubbed=await snapshot(ltr);
 assert.ok(Math.abs(scrubbed.box.width-insets(scrubbed.clipPath)[1]-45)<.02,'held native clip scrubs to the finger');
 await up(scrub.start,openingDelta,.34);await waitFor(`${value('ltr')}===160`);await waitFor(idle('ltr'));
 await close();
 const projected=await catchAt(55),closingDelta=45-projected.shown;
 assert.ok(closingDelta<0);
 await move(projected.start,closingDelta/2,.16);await move(projected.start,closingDelta,.32);
 await up(projected.start,closingDelta,.34);
 assert.equal(await evaluate(value('ltr')),0,'closing velocity projected below threshold resumes conceal despite a lift above threshold');
 await waitFor(idle('ltr'));
 await close();const invalidated=await catchAt(25);
 await evaluate("document.getElementById('ltr-mirror').click();true");
 await waitFor(`!${handle('ltr')}.hasAttribute('data-resizing')`);await waitFor(idle('ltr'));
 await up(invalidated.start,0,.01);
 assert.equal(await evaluate(`${pane('ltr')}.style.marginInlineEnd`),'','mirroring invalidation releases a paused conceal hold');
 await evaluate("document.getElementById('ltr-mirror').click();true");

 // A newer caller-owned logical size must survive old conceal cleanup.
 const logical=cases.find(test=>test.id==='logical');await reset('logical');
 const smaller=await down(logical);await move(smaller,-50,.16);await waitFor(`${value('logical')}===270`);
 await move(smaller,-100,.32);await waitFor(`${value('logical')}===220`);
 await up(smaller,-100,.42);await waitFor(`${value('logical')}===160`);
 await waitFor(`${pane('logical')}.getAnimations().some(animation=>animation.effect.getKeyframes().some(frame=>'clipPath'in frame))`);
 await evaluate("document.getElementById('logical-reset').click();true");await waitFor(`${value('logical')}===320`);await waitFor(idle('logical'));
 const logicalWidth=await evaluate(`${pane('logical')}.getBoundingClientRect().width`);
 if(logicalWidth!==320)console.log('logical retarget',await evaluate(`({inline:${pane('logical')}.getAttribute('style'),css:getComputedStyle(${pane('logical')}).cssText,width:getComputedStyle(${pane('logical')}).width,min:getComputedStyle(${pane('logical')}).minInlineSize,max:getComputedStyle(${pane('logical')}).maxInlineSize,model:${value('logical')}})`));
 assert.equal(logicalWidth,320,'old hold cannot restore 160 over a newer logical 320 commit');

 // A keyed replacement under the same controls ID releases the old target and binds the new one.
 await released(ltr);
 await evaluate(`window.__oldReleasePane=${pane('ltr')};document.getElementById('ltr-replace').click();true`);
 await waitFor(`window.__oldReleasePane!==${pane('ltr')}`);
 assert.equal(await evaluate('window.__oldReleasePane.getAnimations().length'),0,'replacement releases detached target effects');
 await released(ltr);await waitFor(idle('ltr'));

 // Removing the handle must land its effects without waiting for native completion.
 await released(ltr);
 await evaluate("document.getElementById('ltr-mount').click();true");
 await waitFor(`${handle('ltr')}===null`);await waitFor(idle('ltr'));
 assert.equal(await evaluate(`${pane('ltr')}.style.getPropertyValue('clip-path')`),'');
 assert.equal(await evaluate(`${neighbour('ltr')}.style.getPropertyValue('translate')`),'');
 await evaluate("document.getElementById('ltr-mount').click();true");await waitFor(handle('ltr'));

 // Fine-pointer reduction lands autonomously, but never blocks direct tracking.
 await send('Emulation.setEmulatedMedia',{features:[{name:'prefers-reduced-motion',value:'reduce'}]});
 await reset('ltr');const reduced=await down(ltr);
 await move(reduced,-35,.16);await waitFor(`${value('ltr')}===285`);
 await move(reduced,-70,.32);await waitFor(`${value('ltr')}===250`);
 await up(reduced,-70,.34);await waitFor(`${value('ltr')}===320`);
 assert.equal(await evaluate(`${pane('ltr')}.getAnimations().length`),0,'reduced fine-pointer release has no spatial animation');
 assert.equal(await evaluate(`${neighbour('ltr')}.getAnimations().length`),0,'reduced content lands immediately');
 await send('Emulation.setTouchEmulationEnabled',{enabled:true,maxTouchPoints:1});
 assert.equal(await evaluate("matchMedia('(pointer:coarse)').matches"),true,'exercise the real coarse primary-pointer policy');
 await reset('ltr');
 const touch=await evaluate(`(()=>{const r=${handle('ltr')}.querySelector('.astryx-resize-handle-grab').getBoundingClientRect();return{x:r.x+r.width/2,y:r.y+r.height/2};})()`);
 const touchTime=Date.now()/1000;
 const touchPoint=delta=>({x:touch.x+delta,y:touch.y,id:1,radiusX:1,radiusY:1,force:1});
 await send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[touchPoint(0)],timestamp:touchTime});
 await send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[touchPoint(-35)],timestamp:touchTime+.16});await waitFor(`${value('ltr')}===285`);
 await send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[touchPoint(-70)],timestamp:touchTime+.32});await waitFor(`${value('ltr')}===250`);
 await send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[],timestamp:touchTime+.34});
 const fade=await evaluate(`new Promise(resolve=>{let frames=0;const check=()=>{const animations=${pane('ltr')}.getAnimations();if(animations.length||++frames>20){resolve(animations.map(animation=>({frames:animation.effect.getKeyframes(),duration:animation.effect.getTiming().duration})));}else requestAnimationFrame(check);};check();})`);
 await waitFor(`${value('ltr')}===320`);
 assert.equal(fade.length,1,'coarse reduction reveals with one bounded fade');
 assert.ok(fade[0].frames.every(frame=>'opacity'in frame && !('clipPath'in frame) && !('translate'in frame)),'coarse reduction has no spatial travel');
 assert.ok(fade[0].duration>0 && fade[0].duration<=200,'coarse reveal fade is at most 200 ms');
 assert.equal(await evaluate(`${neighbour('ltr')}.getAnimations().length`),0,'coarse reduced content lands immediately');
 await waitFor(idle('ltr'));
 assert.deepEqual(exceptions,[]);
});
console.log('Resizable: native release spring/velocity, logical edges, scale/tempo, conceal/catch, cleanup and reduction');
