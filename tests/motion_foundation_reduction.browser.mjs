import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';
assert.ok(process.env.MOTION_FOUNDATION_URL);
await withTarget(async ({send,evaluate,waitFor,exceptions}) => {
  await send('Page.bringToFront');
  await send('Emulation.setTouchEmulationEnabled',{enabled:false});
  await send('Emulation.setEmulatedMedia',{features:[{name:'prefers-reduced-motion',value:'reduce'}]});
  await send('Page.navigate',{url:process.env.MOTION_FOUNDATION_URL});
  await waitFor('Boolean(window.__motionFoundation)');
  assert.equal(await evaluate('matchMedia("(pointer: coarse)").matches'),false);
  const run=fn=>evaluate('('+fn.toString()+')()');
  const instant=await run(async()=>{
    const F=window.__motionFoundation,box=document.getElementById('motion-a');box.style.cssText='';const a=F.create(box);
    try {const policy=a.reducedMotion(),h=a.animate({x:300},{spring:F.springs.navigationPush});return {policy,finished:await h.finished,x:a.get('x'),animations:box.getAnimations().length};}
    finally {a.dispose();}
  });
  assert.deepEqual(instant,{policy:'instant',finished:true,x:300,animations:0});
  await send('Emulation.setDeviceMetricsOverride',{width:800,height:600,deviceScaleFactor:1,mobile:true});
  await send('Emulation.setTouchEmulationEnabled',{enabled:true,maxTouchPoints:1});
  await waitFor('matchMedia("(pointer: coarse)").matches');
  const late=await run(async()=>{
    const F=window.__motionFoundation,box=document.getElementById('motion-a');box.style.cssText='';const a=F.create(box);
    try {
      const policy=a.reducedMotion(),h=a.animate({x:300},{spring:F.springs.navigationPush}),start=await h.started;
      const animated=box.getAnimations().flatMap(animation=>animation.effect.getKeyframes().flatMap(frame=>Object.keys(frame).filter(key=>!['offset','easing','composite','computedOffset'].includes(key))));
      await new Promise(resolve=>setTimeout(resolve,Math.max(0,start+60-performance.now())));
      while(performance.now()<start+180){}
      await new Promise(resolve=>setTimeout(resolve,Math.max(0,start+230-performance.now())));
      const style=getComputedStyle(box);
      return {policy,at:performance.now()-start,opacity:Number(style.opacity),translate:style.translate,animated};
    } finally {a.dispose();}
  });
  assert.equal(late.policy,'crossfade');assert.equal(late.translate,'300px');assert.ok(Math.abs(late.opacity-1)<.005,JSON.stringify(late));
  assert.ok(late.animated.includes('opacity'));assert.ok(late.animated.every(key=>key==='opacity'),JSON.stringify(late));
  const held=[];
  for(const action of ['finish','play']) {
    const result=await evaluate(`(async()=>{
      const F=window.__motionFoundation,box=document.getElementById('motion-a');box.style.cssText='';const a=F.create(box);
      try {
        const h=a.animate({x:300},{spring:F.springs.navigationPush});
        const held=box.getAnimations();for(const animation of held)animation.pause();
        await new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>setTimeout(resolve,40))));
        for(const animation of held)animation.${action}();
        const finished=await h.finished;
        await Promise.all(box.getAnimations().filter(animation=>animation.pending||animation.playState==='running').map(animation=>animation.finished.catch(error=>{if(!(error instanceof DOMException&&error.name==='AbortError'))throw error;})));
        const style=getComputedStyle(box);return {finished,opacity:Number(style.opacity),translate:style.translate};
      }finally{a.dispose();}
    })()`);
    assert.deepEqual(result,{finished:true,opacity:1,translate:'300px'},action);held.push({action,...result});
  }
  const borrowed=await run(async()=>{
    const F=window.__motionFoundation,box=document.getElementById('motion-a');box.style.cssText='';
    const style=document.createElement('style');style.textContent='#motion-a { opacity:.4 }';document.head.append(style);
    const a=F.create(box);
    try {
      const h=a.animate({x:240},{spring:F.springs.navigationPush});await h.finished;
      await new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)));
      return {inline:box.style.opacity,computed:Number(getComputedStyle(box).opacity),x:a.get('x')};
    } finally {a.dispose();style.remove();}
  });
  assert.deepEqual(borrowed,{inline:'',computed:.4,x:240});
  await send('Emulation.setTouchEmulationEnabled',{enabled:false});
  await send('Emulation.setEmulatedMedia',{features:[{name:'prefers-reduced-motion',value:'no-preference'}]});
  const marker=await run(()=>{
    const F=window.__motionFoundation,box=document.getElementById('motion-a');const a=F.create(box);
    try {
      const before=a.reducedMotion();F.reduction.setRootReducedMotionMark(document.documentElement,true);
      const marked=a.reducedMotion();F.reduction.setRootReducedMotionMark(document.documentElement,false);
      return {before,marked,after:a.reducedMotion()};
    } finally {F.reduction.setRootReducedMotionMark(document.documentElement,false);a.dispose();}
  });
  assert.deepEqual(marker,{before:'off',marked:'instant',after:'off'});
  await run(()=>{window.__motionFoundation.cleanup();return true;});
  assert.equal(await evaluate('document.getAnimations().length'),0);assert.deepEqual(exceptions,[]);
  console.log('Shared motion reduction: native fine/coarse media policy, opacity-only late dip on original200ms clock, pre-start pause/finish/resume landings, borrowed stylesheet opacity, private root mark/remove and disposal passed. '+JSON.stringify({instant,late,held,borrowed,marker}));
});
