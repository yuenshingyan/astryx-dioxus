import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {withTarget} from './card_metrics.mjs';

const url = process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8297';
const presentation = readFileSync(new URL('../src/motion/presentation.rs', import.meta.url), 'utf8');
const endHold = Number(presentation.match(/const END_HOLD_MS: f64 = ([\d_]+)\.0/)[1].replaceAll('_', ''));
const near = (actual, expected, tolerance, message) => assert.ok(Math.abs(actual - expected) <= tolerance, `${message}: ${actual} vs ${expected}`);

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls:['https://*']});
  await send('Emulation.setTouchEmulationEnabled', {enabled:true,maxTouchPoints:1});
  await send('Page.addScriptToEvaluateOnNewDocument',{source:`window.motionErrors=[]; const report=console.error; console.error=function(...args){motionErrors.push(args.map(String)); return report.apply(this,args);};`});
  await send('Page.navigate', {url});
  await send('Page.bringToFront');
  await send('Emulation.setFocusEmulationEnabled',{enabled:true});
  await waitFor("document.getElementById('motion-switch')?.role === 'switch'");
  await evaluate(`(() => {
    window.motionInput = document.getElementById('motion-switch');
    window.motionControl = motionInput.parentElement;
    window.motionRow = motionControl.parentElement;
    window.motionTrack = motionInput.nextElementSibling;
    window.motionThumb = motionTrack.firstElementChild;
    window.motionExample = document.getElementById('switch-motion-example');
    motionExample.scrollIntoView({block:'center'});
    window.nativeEffects = [];
    for (const element of [motionTrack, motionThumb]) {
      const animate = element.animate;
      element.animate = function(...args) {
        const animation = animate.apply(this,args);
        nativeEffects.push({element:this,animation});
        return animation;
      };
    }
    window.motionFrames = () => new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)));
    window.motionEffect = (element,property,pseudo=null) => nativeEffects.filter(entry =>
      entry.element === element && (entry.animation.effect.pseudoElement || null) === pseudo
      && entry.animation.effect.getKeyframes().some(frame=>frame[property] !== undefined)).at(-1)?.animation;
    window.effectRecord = (element,property,pseudo=null) => {
      const animation = motionEffect(element,property,pseudo);
      if (!animation) return null;
      const effect = animation.effect;
      return {frames:effect.getKeyframes(),duration:effect.getComputedTiming().duration,
        startTime:animation.startTime,currentTime:animation.currentTime};
    };
    window.motionSettled = async () => {
      const deadline = performance.now()+10000;
      do {
        if (![motionThumb,motionTrack].some(element=>element.getAnimations().some(animation=>
          animation.pending || ['running','paused'].includes(animation.playState)))) {
          await motionFrames();
          return;
        }
        if (performance.now()>deadline) throw Error('Switch motion did not settle');
        await new Promise(requestAnimationFrame);
      } while (motionInput.isConnected);
    };
    window.motionColor = color => {
      const context = document.createElement('canvas').getContext('2d',{willReadFrequently:true});
      context.fillStyle = color; context.fillRect(0,0,1,1);
      return [...context.getImageData(0,0,1,1).data].slice(0,3);
    };
    window.motionComposite = () => {
      const base = motionColor(getComputedStyle(motionTrack).backgroundColor);
      const fade = motionColor(getComputedStyle(motionTrack,'::after').backgroundColor);
      const opacity = Number(getComputedStyle(motionTrack,'::after').opacity);
      return base.map((value,index)=>value*(1-opacity)+fade[index]*opacity);
    };
  })()`);
  await waitFor("motionRow.dataset.astryxSwitchMotion === 'touch'").catch(async error=>{
    console.error(await evaluate('motionErrors'));
    throw error;
  });
  const click = id => evaluate(`document.getElementById(${JSON.stringify(id)}).click()`);
  const settled = () => evaluate('motionSettled()');
  const effect = (property,pseudo=null,part='motionThumb') => evaluate(`effectRecord(${part},${JSON.stringify(property)},${JSON.stringify(pseudo)})`);
  const point = () => evaluate(`(() => { motionControl.scrollIntoView({block:'center'}); const box=motionControl.getBoundingClientRect(); return {x:box.x+box.width/2,y:box.y+box.height/2}; })()`);
  const touch = (type,point) => send('Input.dispatchTouchEvent',{type,touchPoints:point?[{...point,id:1}]:[]});
  const frames = () => evaluate('motionFrames()');
  const movingDuration = record => {
    const moving = record.duration-endHold;
    assert.ok(moving > 0, 'native curve has a moving span before its compositor end hold');
    near(record.frames.at(-2).computedOffset*record.duration,moving,.001,'end-hold boundary agrees with baked keyframes');
    return moving;
  };

  // The caller's value starts a real critical spring, not a CSS transition.
  await click('switch-motion-value');
  await waitFor("motionInput.dataset.checked === 'true'");
  const travel = await effect('translate');
  const duration = movingDuration(travel);
  const firstX = parseFloat(travel.frames[0].translate);
  near(firstX,-16,.000001,'CSS inset rebase retains the outgoing off position');
  for (const frame of travel.frames.slice(1,-2).filter((_,index)=>index%3===0)) {
    const seconds = frame.computedOffset*travel.duration/1000;
    const omega = 2*Math.PI/.3;
    near(parseFloat(frame.translate),-16*(1+omega*seconds)*Math.exp(-omega*seconds),.01,'thumb uses source travel spring');
  }
  await settled();
  assert.equal(await evaluate('getComputedStyle(motionThumb).transitionProperty'), 'none');
  assert.equal(await evaluate("motionTrack.style.getPropertyValue('background-color')"), '');

  await evaluate("motionExample.style.setProperty('--_astryx-motion-tempo','2')");
  await click('switch-motion-value');
  await waitFor("motionInput.dataset.checked === 'false'");
  near(movingDuration(await effect('translate')),duration*2,.01,'travel resolves scoped theme tempo');
  await settled();
  await evaluate("motionExample.style.removeProperty('--_astryx-motion-tempo')");

  // A quick lift keeps its minimum on the compositor clock, including after start notification.
  const start = await point();
  await touch('touchStart',start);
  await frames();
  await touch('touchEnd');
  const scale = await effect('scale');
  assert.ok(movingDuration(scale)>200,'minimum lift is not lost by treating engine seconds as milliseconds');
  await settled();
  if (await evaluate('motionInput.checked')) { await click('switch-motion-value'); await settled(); }

  // A flip previews the actual opposite fill, holds it through commit, and reverses continuously.
  const dragStart = await point();
  await touch('touchStart',dragStart);
  await touch('touchMove',{...dragStart,x:dragStart.x+28});
  await waitFor("motionInput.dataset.switchPreview === 'on'");
  assert.equal(await evaluate("getComputedStyle(motionTrack,'::after').backgroundColor"),
    await evaluate("(() => { const node=document.createElement('span'); node.style.color='var(--color-accent)'; motionExample.append(node); const color=getComputedStyle(node).color; node.remove(); return color; })()"),
    'opposite fill is the on fill, not a transient fallback transition color');
  await touch('touchEnd');
  await waitFor("motionInput.dataset.checked === 'true'");
  await waitFor("motionTrack.style.getPropertyValue('background-color') !== ''");
  await click('switch-motion-accept');
  await waitFor("document.getElementById('switch-motion-accept').getAttribute('aria-pressed') === 'false'");
  const reversal = await evaluate(`(async () => {
    const running = motionEffect(motionTrack,'opacity','::after');
    running.pause(); running.currentTime=100;
    await motionFrames();
    const before=motionComposite();
    const beforeState={base:getComputedStyle(motionTrack).backgroundColor,fade:getComputedStyle(motionTrack,'::after').backgroundColor,opacity:getComputedStyle(motionTrack,'::after').opacity,checked:motionInput.checked,hold:motionTrack.style.backgroundColor,animation:effectRecord(motionTrack,'opacity','::after')};
    motionInput.click();
    const record=effectRecord(motionTrack,'opacity','::after');
    const base=motionColor(getComputedStyle(motionTrack).backgroundColor);
    const fade=motionColor(getComputedStyle(motionTrack,'::after').backgroundColor);
    const opacity=Number(record.frames[0].opacity);
    return {before,beforeState,base,fade,opacity,record,after:base.map((value,index)=>value*(1-opacity)+fade[index]*opacity)};
  })()`);
  // Preserve this failure without preventing the remaining lifecycle checks.
  // It is rethrown below; this diagnostic is not skipped or treated as a pass.
  let reversalFailure;
  try {
    reversal.before.forEach((value,index)=>near(reversal.after[index],value,1,'reversing a held fill preserves the painted color'));
  } catch (error) {
    reversalFailure = error;
    console.error('Paused-fade reversal failed:', JSON.stringify(reversal));
  }
  await settled();
  assert.equal(await evaluate('motionInput.checked'),true,'refused request retains caller value');
  assert.equal(await evaluate("motionTrack.style.getPropertyValue('background-color')"),'','held fill is released');
  await click('switch-motion-accept');
  await click('switch-motion-value');
  await settled();

  // A mode change while held removes autonomous lift, not direct finger positioning.
  const reducedStart = await point();
  await touch('touchStart',reducedStart);
  await touch('touchMove',{...reducedStart,x:reducedStart.x+8});
  await waitFor("motionInput.hasAttribute('data-switch-preview')");
  await send('Emulation.setEmulatedMedia',{features:[{name:'prefers-reduced-motion',value:'reduce'}]});
  await waitFor("getComputedStyle(motionThumb).scale === 'none' || getComputedStyle(motionThumb).scale === '1'");
  const reducedX = await evaluate('parseFloat(getComputedStyle(motionThumb).translate)');
  near(reducedX,8,.000001,'preference change retains direct target');
  await touch('touchCancel');
  await settled();
  near(await evaluate('parseFloat(getComputedStyle(motionThumb).translate) || 0'),0,.000001,'cancel returns unchanged value at once');

  // A reduced-motion flip creates exactly one thumb dip across the controlled commit.
  await evaluate('nativeEffects.length=0');
  const flipStart = await point();
  await touch('touchStart',flipStart);
  await touch('touchMove',{...flipStart,x:flipStart.x+28});
  await waitFor("motionInput.dataset.switchPreview === 'on'");
  await touch('touchEnd');
  await waitFor("motionInput.dataset.checked === 'true'");
  await settled();
  const dipHalves = await evaluate(`nativeEffects.filter(({element,animation})=>element===motionThumb
    && !animation.effect.pseudoElement && animation.effect.getKeyframes().some(frame=>frame.opacity !== undefined))
    .map(({animation})=>{ const frames=animation.effect.getKeyframes();
      return [Number(frames[0].opacity),Number(frames.at(-1).opacity)]; })`);
  // The shared plan implements one dip with two native effects: out, then in.
  assert.equal(dipHalves.filter(([from,to])=>from>to).length,1,'one real opacity dip, not a restarted dip on commit');
  assert.deepEqual(dipHalves,[[1,0],[0,1]],'the dip has exactly one fade-out and one fade-in');

  await send('Emulation.setEmulatedMedia',{features:[]});
  await click('switch-motion-value'); await settled();
  const sizeStart = await point();
  await touch('touchStart',sizeStart);
  await touch('touchMove',{...sizeStart,x:sizeStart.x+8});
  await waitFor("motionInput.hasAttribute('data-switch-preview')");
  await click('switch-motion-size');
  await waitFor("motionControl.dataset.size === 'sm' && !motionInput.hasAttribute('data-switch-preview')");
  near(await evaluate('parseFloat(getComputedStyle(motionThumb).translate) || 0'),0,.000001,'density change cancels stale tracking position');
  await touch('touchCancel');
  await click('switch-motion-value');
  await waitFor("motionInput.dataset.checked === 'true'");
  near(parseFloat((await effect('translate')).frames[0].translate),-12,.000001,'new density uses its measured travel');
  await settled();

  await click('switch-motion-value');
  await waitFor("motionInput.dataset.checked === 'false'");
  await click('switch-motion-disabled');
  await waitFor("motionInput.getAttribute('aria-disabled') === 'true' && !motionRow.hasAttribute('data-astryx-switch-motion')");
  assert.ok(await evaluate("nativeEffects.every(({animation})=>animation.playState==='idle' || animation.playState==='finished')"),'disabling releases owned native effects');
  assert.equal(await evaluate("motionTrack.style.getPropertyValue('--_switch-fade-fill')"),'');
  await click('switch-motion-disabled');
  await waitFor("motionRow.dataset.astryxSwitchMotion === 'touch'");
  const removalStart = await point();
  await touch('touchStart',removalStart);
  await click('switch-motion-mount');
  await waitFor('!motionInput.isConnected');
  assert.ok(await evaluate("nativeEffects.every(({animation})=>animation.playState==='idle' || animation.playState==='finished')"),'removal cancels captured effects');
  assert.equal(await evaluate('motionRow.hasAttribute("data-astryx-switch-motion")'),false);
  await touch('touchCancel');
  assert.deepEqual(await evaluate('motionErrors'),[]);
  assert.deepEqual(exceptions,[]);
  if (reversalFailure) throw reversalFailure;
});
console.log('Rust Switch touch motion: native spring/tempo, lift clock, fill reversal, reduced tracking/single dip, density, disable and removal');
