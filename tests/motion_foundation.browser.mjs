import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';
assert.ok(process.env.MOTION_FOUNDATION_URL);
await withTarget(async ({send,evaluate,waitFor,exceptions}) => {
  await send('Page.bringToFront');
  await send('Emulation.setEmulatedMedia',{features:[{name:'prefers-reduced-motion',value:'no-preference'}]});
  await send('Page.navigate',{url:process.env.MOTION_FOUNDATION_URL});
  await waitFor('Boolean(window.__motionFoundation)');
  const run=fn=>evaluate('('+fn.toString()+')()');
  const seek=await run(async()=>{
    const F=window.__motionFoundation,box=document.getElementById('motion-a');
    box.style.cssText='';const a=F.create(box);
    try {
      const h=a.animate({x:300,opacity:.4},{spring:F.springs.quickChange});
      await h.started;const animations=box.getAnimations();
      const starts=animations.map(a=>Number(a.startTime));
      for(const animation of animations)animation.pause();
      let worstX=0,worstOpacity=0,worstLiveX=0,worstLiveOpacity=0,pausedVelocity=0;
      const duration=h.curve('x').duration*1000+64;
      for(let t=0;t<=duration;t+=4){
        for(const animation of animations)animation.currentTime=t;
        const style=getComputedStyle(box);
        worstX=Math.max(worstX,Math.abs((Number.parseFloat(style.translate)||0)-a.get('x',starts[0]+t)));
        worstOpacity=Math.max(worstOpacity,Math.abs(Number(style.opacity)-a.get('opacity',starts[0]+t)));
        worstLiveX=Math.max(worstLiveX,Math.abs((Number.parseFloat(style.translate)||0)-a.get('x')));
        worstLiveOpacity=Math.max(worstLiveOpacity,Math.abs(Number(style.opacity)-a.get('opacity')));
        pausedVelocity=Math.max(pausedVelocity,Math.abs(a.getVelocity('x')),Math.abs(a.getVelocity('opacity')));
      }
      for(const animation of animations)animation.currentTime=20_000;
      return {count:animations.length,starts,worstX,worstOpacity,worstLiveX,worstLiveOpacity,pausedVelocity,analyticVelocity:a.getVelocity('x',starts[0]+20),heldX:Number.parseFloat(getComputedStyle(box).translate),heldOpacity:Number(getComputedStyle(box).opacity)};
    } finally {a.dispose();}
  });
  assert.equal(seek.count,2);assert.equal(new Set(seek.starts).size,1);
  // Original interaction.browser.spec.ts precisions, unchanged.
  assert.ok(seek.worstX<.26,JSON.stringify(seek));assert.ok(seek.worstOpacity<.0045,JSON.stringify(seek));
  assert.equal(seek.heldX,300);assert.equal(seek.heldOpacity,.4);
  assert.ok(seek.worstLiveX<.26,JSON.stringify(seek));assert.ok(seek.worstLiveOpacity<.0045,JSON.stringify(seek));
  assert.equal(seek.pausedVelocity,0);assert.ok(seek.analyticVelocity>0,'explicit-time velocity remains an analytic query while the native effects are paused');
  const grouped=await run(async()=>{
    const F=window.__motionFoundation,box=document.getElementById('motion-a'),other=document.getElementById('motion-b');
    box.style.cssText='';other.style.cssText='';const a=F.create(box),b=F.create(other);
    try {
      await new Promise(resolve=>requestAnimationFrame(()=>setTimeout(resolve,0)));
      const first=a.animate({x:300},{spring:{response:.6,dampingRatio:1}});
      requestAnimationFrame(()=>{const end=performance.now()+3;while(performance.now()<end){}});
      const next=b.animate({x:300},{spring:{response:.6,dampingRatio:1}});
      const starts=await Promise.all([first.started,next.started]);
      const [aa]=box.getAnimations(),[bb]=other.getAnimations(),apart=[];
      for(let i=0;i<20;i++){
        await new Promise(resolve=>requestAnimationFrame(resolve));
        if(aa.currentTime==null||bb.currentTime==null)break;
        apart.push(Math.abs(Number(aa.currentTime)-Number(bb.currentTime)));
      }
      return {starts,startTimes:[Number(aa.startTime),Number(bb.startTime)],apart};
    } finally {a.dispose();b.dispose();}
  });
  assert.ok(grouped.apart.length>5,JSON.stringify(grouped));
  assert.equal(grouped.starts[0],grouped.starts[1]);assert.equal(grouped.startTimes[0],grouped.startTimes[1]);assert.equal(Math.max(...grouped.apart),0);
  const identity=await run(async()=>{
    const F=window.__motionFoundation,box=document.getElementById('motion-a');box.style.cssText='';
    const child=document.createElement('div');child.style.cssText='position:fixed;top:10px;left:10px;width:4px;height:4px';box.append(child);
    const a=F.create(box);
    try {
      await a.animate({x:120},{spring:{response:.1,dampingRatio:1}}).finished;
      await a.animate({x:0},{spring:{response:.1,dampingRatio:1}}).finished;
      await new Promise(resolve=>{const tick=()=>box.getAnimations().length===0&&box.style.willChange===''?resolve():requestAnimationFrame(tick);requestAnimationFrame(tick);});
      const r=child.getBoundingClientRect();return {translate:box.style.translate,top:r.top,left:r.left};
    } finally {a.dispose();child.remove();}
  });
  assert.deepEqual(identity,{translate:'',top:10,left:10});
  const hidden=await run(async()=>{
    const F=window.__motionFoundation,box=document.getElementById('motion-a');box.style.cssText='';
    const style=document.createElement('style');style.textContent='#motion-a {opacity:0}';document.head.append(style);
    const a=F.create(box);
    try {
      a.set({opacity:0});await a.animate({opacity:1},{spring:{response:.3,dampingRatio:1}}).finished;
      await new Promise(resolve=>{const tick=()=>box.getAnimations().length===0?resolve():requestAnimationFrame(tick);requestAnimationFrame(tick);});
      await new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)));
      return {inline:box.style.opacity,computed:getComputedStyle(box).opacity};
    } finally {a.dispose();style.remove();}
  });
  assert.deepEqual(hidden,{inline:'1',computed:'1'});
  const backdrop=await run(async()=>{
    const F=window.__motionFoundation,dialog=document.getElementById('motion-dialog');dialog.showModal();
    const a=F.create(dialog,{pseudoElement:'::backdrop',base:{opacity:0}});
    try {
      a.set({opacity:0});await a.animate({opacity:1},{spring:F.springs.alertPresent}).started;
      const animations=document.getAnimations().filter(animation=>animation.effect.target===dialog);
      const start=Number(animations[0].startTime);for(const animation of animations)animation.pause();
      let worst=0;
      for(let t=0;t<=400;t+=5){for(const animation of animations)animation.currentTime=t;worst=Math.max(worst,Math.abs(Number(getComputedStyle(dialog,'::backdrop').opacity)-a.get('opacity',start+t)));}
      for(const animation of animations)animation.currentTime=20_000;
      return {count:animations.length,worst,held:Number(getComputedStyle(dialog,'::backdrop').opacity)};
    } finally {a.dispose();dialog.close();}
  });
  assert.equal(backdrop.count,1);assert.ok(backdrop.worst<.0045,JSON.stringify(backdrop));assert.equal(backdrop.held,1);
  await run(()=>{window.__motionFoundation.cleanup();return true;});
  assert.equal(await evaluate('document.getAnimations().length'),0);assert.deepEqual(exceptions,[]);
  console.log('Shared motion: native WAAPI analytic seek (original0.26px/0.0045 bounds), shared commit clocks, end holds, identity/fixed-child release, stylesheet fade ownership, backdrop seek and disposal passed. '+JSON.stringify({seek,grouped,identity,hidden,backdrop}));
});
