import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {withTarget} from './card_metrics.mjs';

const url = process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8297';
const source = readFileSync(new URL('../src/motion/presentation.rs',import.meta.url),'utf8');
const endHold = Number(source.match(/const END_HOLD_MS: f64 = ([\d_]+)\.0/)[1].replaceAll('_',''));
const profiles = [
  {name:'fine',isCoarse:false,isTouchRelease:false,isRtl:false},
  {name:'coarse-ltr',isCoarse:true,isTouchRelease:false,isRtl:false},
  {name:'coarse-rtl',isCoarse:true,isTouchRelease:false,isRtl:true},
  {name:'fine-touch-release',isCoarse:false,isTouchRelease:true,isRtl:true},
  {name:'marked-coarse',isCoarse:true,isTouchRelease:false,isRtl:false,isMarked:true},
];

for (const profile of profiles) {
  await withTarget(async ({send,evaluate,waitFor,exceptions}) => {
    await send('Network.enable');
    await send('Network.setBlockedURLs',{urls:['https://*']});
    await send('Emulation.setTouchEmulationEnabled',{enabled:profile.isCoarse,maxTouchPoints:1});
    await send('Emulation.setEmulatedMedia',{features:[{name:'prefers-reduced-motion',value:profile.isMarked?'no-preference':'reduce'}]});
    await send('Page.addScriptToEvaluateOnNewDocument',{source:`window.selectionErrors=[]; const report=console.error; console.error=function(...args){selectionErrors.push(args.map(String));return report.apply(this,args);};`});
    await send('Page.navigate',{url});
    await send('Page.bringToFront');
    await send('Emulation.setFocusEmulationEnabled',{enabled:true});
    await waitFor("document.querySelector('#segmented-motion-example [role=radiogroup]')?.hasAttribute('data-segmented-lens')");
    await evaluate(`(async () => {
      await document.fonts.ready;
      window.selectionRoot=document.querySelector('#segmented-motion-example [role=radiogroup]');
      selectionRoot.setAttribute('dir',${JSON.stringify(profile.isRtl?'rtl':'ltr')});
      if (${Boolean(profile.isMarked)}) selectionRoot.setAttribute('data-astryx-reduced-motion','');
      selectionRoot.style.setProperty('--_astryx-motion-tempo','2');
      selectionRoot.scrollIntoView({block:'center'});
      window.selectionItem=value=>selectionRoot.querySelector('[data-value="'+value+'"]');
      window.selectionFrames=()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)));
      window.selectionEffects=[];
      const animate=selectionRoot.animate;
      selectionRoot.animate=function(...args){
        const animation=animate.apply(this,args);
        const entry={animation,pseudo:animation.effect.pseudoElement,frames:animation.effect.getKeyframes(),duration:animation.effect.getComputedTiming().duration};
        selectionEffects.push(entry);
        animation.ready.then(()=>{entry.start=animation.startTime;},()=>{});
        return animation;
      };
      window.selectionSettled=async()=>{
        const deadline=performance.now()+10000;
        let stable=0;
        while(stable<2){
          const active=animation=>animation.pending||['running','paused'].includes(animation.playState);
          const hasMotion=selectionEffects.some(({animation})=>active(animation))
            ||selectionRoot.getAnimations({subtree:true}).some(active);
          stable=hasMotion?0:stable+1;
          if(performance.now()>deadline)throw Error('SegmentedControl fade did not settle');
          await new Promise(requestAnimationFrame);
        }
      };
      window.selectionFades=()=>selectionEffects.filter(entry=>{
        const opacity=entry.frames.map(frame=>Number(frame.opacity)).filter(Number.isFinite);
        return opacity.length>0&&Math.max(...opacity)>Math.min(...opacity);
      });
      // Hold the commit task to distinguish synchronized compositor starts from CSS transitions.
      const observer=new MutationObserver(()=>{
        observer.disconnect();
        const end=performance.now()+120;
        while(performance.now()<end){}
      });
      observer.observe(selectionRoot,{subtree:true,attributes:true,attributeFilter:['aria-checked']});
      await selectionFrames();
    })()`);
    assert.equal(await evaluate("matchMedia('(pointer: coarse)').matches"),profile.isCoarse);
    if (profile.isTouchRelease) {
      // A hybrid device can deliver a finger without changing its primary-pointer media query.
      // Dispatch through the actual Rust pointer listeners; their capture release performs the click.
      await evaluate(`(() => {
        const origin=selectionItem('grid'),destination=selectionItem('list');
        const first=origin.getBoundingClientRect(),last=destination.getBoundingClientRect();
        const event=(type,x,y,buttons)=>new PointerEvent(type,{bubbles:true,isPrimary:true,pointerId:71,pointerType:'touch',button:0,buttons,clientX:x,clientY:y});
        origin.dispatchEvent(event('pointerdown',first.x+first.width/2,first.y+first.height/2,1));
        origin.dispatchEvent(event('pointerup',last.x+last.width/2,last.y+last.height/2,0));
      })()`);
    } else {
      await evaluate("selectionItem('list').click()");
    }
    await waitFor("selectionItem('list').getAttribute('aria-checked') === 'true'");
    await evaluate('selectionSettled()');
    const fades=await evaluate('selectionFades().map(({pseudo,frames,duration,start})=>({pseudo,frames,duration,start}))');
    if (!profile.isCoarse&&!profile.isTouchRelease) {
      assert.deepEqual(fades,[],'a fine-pointer reduced change lands without an opacity animation');
    } else {
      assert.equal(fades.length,2,`${profile.name}: one arriving and one leaving opacity effect`);
      const arriving=fades.find(entry=>entry.pseudo==='::before');
      const leaving=fades.find(entry=>entry.pseudo==='::after');
      assert.ok(arriving&&leaving,'both real pseudo-elements are animated');
      assert.equal(Number(arriving.frames[0].opacity),0,'the new lens is a true entrance');
      assert.equal(Number(arriving.frames.at(-1).opacity),1);
      assert.equal(Number(leaving.frames[0].opacity),1);
      assert.equal(Number(leaving.frames.at(-1).opacity),0);
      for(const effect of fades){
        assert.ok(Math.abs(effect.duration-endHold-200)<.001,'the reduced clock is 200ms, independent of spring tempo');
        assert.ok(effect.frames.every(frame=>!('translate'in frame)&&!('scale'in frame)&&!('transform'in frame)),'only opacity moves while the surfaces are visible');
        assert.ok(Number.isFinite(effect.start),'the native start was observed before teardown');
      }
      assert.equal(arriving.start,leaving.start,'both layers share the compositor clock after a held commit task');
    }
    assert.equal(await evaluate("getComputedStyle(selectionRoot,'::before').transform"),'none');
    assert.equal(await evaluate('selectionRoot.getAnimations().length'),0,'no native hold remains after arrival');
    assert.equal(await evaluate("selectionEffects.every(({animation})=>animation.playState==='idle'||animation.playState==='finished')"),true,'captured pseudo-element effects also release their native holds');
    assert.equal(await evaluate("selectionRoot.hasAttribute('data-segmented-compositor-fade')"),false,'landed layers release their compositor marker');
    const effectCount=await evaluate('selectionEffects.length');
    await evaluate("document.getElementById('segmented-motion-accept').click()");
    await waitFor("document.getElementById('segmented-motion-accept').getAttribute('aria-pressed') === 'false'");
    await evaluate("selectionItem('table').click()");
    await evaluate('selectionFrames()');
    assert.equal(await evaluate("selectionItem('list').getAttribute('aria-checked')"),'true','the caller can refuse a selection');
    assert.equal(await evaluate('selectionEffects.length'),effectCount,'a refused programmatic request starts no new motion');
    await evaluate("document.getElementById('segmented-motion-value').click()");
    await waitFor("selectionItem('grid').getAttribute('aria-checked') === 'true'");
    const outgoing=await evaluate('selectionEffects.length');
    await evaluate("document.getElementById('segmented-motion-value').click()");
    await waitFor("selectionItem('list').getAttribute('aria-checked') === 'true'");
    assert.ok(await evaluate(`selectionEffects.slice(0,${outgoing}).every(({animation})=>animation.playState==='idle'||animation.playState==='finished')`),'replacing a selection cancels its old effects');
    await evaluate("document.getElementById('segmented-motion-mount').click()");
    await waitFor('!selectionRoot.isConnected');
    assert.equal(await evaluate("selectionRoot.hasAttribute('data-segmented-compositor-fade')"),false,'unmount releases the presentation marker');
    assert.ok(await evaluate("selectionEffects.every(({animation})=>animation.playState==='idle'||animation.playState==='finished')"),'unmount releases every captured native effect');
    for(const pseudo of ['before','after'])assert.equal(await evaluate(`selectionRoot.style.getPropertyValue('--astryx-motion-will-change-${pseudo}')`),'','owned promotion is released');
    assert.deepEqual(await evaluate('selectionErrors'),[]);
    assert.deepEqual(exceptions,[]);
  });
}
console.log('Rust SegmentedControl: native entrance/leaving fades, fine instant and hybrid touch-release policy, synchronized 200ms clock, RTL, refusal, replacement and unmount');
