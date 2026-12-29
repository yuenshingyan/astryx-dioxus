// Exercise the compiled Rust component, not the removed JavaScript adapter.
import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

const url = process.env.PROGRESS_BAR_URL ?? 'http://127.0.0.1:8299';
const root = "document.getElementById('pg-changing')";
const fill = `${root}.querySelector('.astryx-progress-bar-fill')`;
const near = (actual, expected, message) => assert.ok(Math.abs(actual - expected) < .1, `${message}: ${actual} vs ${expected}`);

for (const isCoarse of [false, true]) {
  await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
    await send('Network.enable');
    await send('Network.setBlockedURLs', {urls: ['https://*']});
    await send('Emulation.setTouchEmulationEnabled', {enabled: isCoarse, maxTouchPoints: 1});
    await send('Emulation.setEmulatedMedia', {features: [
      {name: 'prefers-reduced-motion', value: 'no-preference'},
      {name: 'forced-colors', value: 'none'},
    ]});
    await send('Page.navigate', {url});
    await send('Page.bringToFront');
    await waitFor(`${root}?.getAttribute('data-astryx-progress-bar-motion') === 'active'`);
    assert.equal(await evaluate("matchMedia('(pointer: coarse)').matches"), isCoarse);
    await evaluate(`(() => {
      const style = document.createElement('style');
      style.textContent = '#pg-changing {width:200px!important;--duration-medium:calc(300ms * 2);--ease-standard:cubic-bezier(.24,1,.4,1);}';
      document.head.append(style);
    })()`);
    await waitFor(`${root}.querySelector('.astryx-progress-bar-track').getBoundingClientRect().width === 200`);
    assert.equal(await evaluate(`${fill}.getAnimations().length`), 0, 'mount does not animate');
    await evaluate(`(() => {
      window.progressEdge = () => {
        const track = ${root}.querySelector('.astryx-progress-bar-track').getBoundingClientRect();
        return ${fill}.getBoundingClientRect().right - track.left;
      };
      document.getElementById('pg-to-90').click();
    })()`);
    await waitFor(`${root}.querySelector('[role=progressbar]').getAttribute('aria-valuenow') === '90' && ${fill}.getAnimations().length === 1`);
    const move = await evaluate(`(() => {
      const animation = ${fill}.getAnimations()[0];
      animation.pause(); animation.currentTime = 0;
      const start = progressEdge(); animation.currentTime = 300;
      const reference = new Animation(new KeyframeEffect(null, null, {duration:600,easing:animation.effect.getTiming().easing,fill:'both'}));
      reference.currentTime = 300;
      return {start, middle:progressEdge(), eased:reference.effect.getComputedTiming().progress,
        duration:animation.effect.getTiming().duration, easing:animation.effect.getTiming().easing,
        keys:Object.keys(animation.effect.getKeyframes()[0])};
    })()`);
    assert.equal(move.duration, 600, 'full theme duration under either pointer');
    assert.equal(move.easing, 'cubic-bezier(0.24, 1, 0.4, 1)');
    near(move.start, 20, 'move starts at drawn edge');
    near(move.middle, 20 + 160 * move.eased, 'theme easing');
    assert.ok(!move.keys.some(key => /outline|border|width/.test(key)), 'only transform animates');
    await evaluate("document.getElementById('pg-to-10').click()");
    await waitFor(`${root}.querySelector('[role=progressbar]').getAttribute('aria-valuenow') === '10'`);
    const reversal = await evaluate(`(() => {
      const animations = ${fill}.getAnimations();
      window.returnAnimation = animations[0]; returnAnimation.pause(); returnAnimation.currentTime = 0;
      return {duration:returnAnimation.effect.getTiming().duration, start:progressEdge(), count:animations.length};
    })()`);
    assert.equal(reversal.duration, 600, 'reversal does not shorten the theme clock');
    assert.equal(reversal.count, 1);
    near(reversal.start, move.middle, 'reversal starts at the current drawing');
    await evaluate("document.getElementById('pg-to-10').click()");
    assert.equal(await evaluate(`${fill}.getAnimations()[0] === returnAnimation`), true, 'same target retains the move');
    await send('Emulation.setEmulatedMedia', {features: [{name:'prefers-reduced-motion',value:'reduce'}]});
    await waitFor(`${fill}.getAnimations().length === 0`);
    await evaluate("document.getElementById('pg-to-90').click()");
    await waitFor(`${root}.querySelector('[role=progressbar]').getAttribute('aria-valuenow') === '90'`);
    assert.equal(await evaluate(`${fill}.getAnimations().length`), 0, 'reduced motion lands immediately');
    near(await evaluate('progressEdge()'), 180, 'reduced-motion target');
    assert.deepEqual(exceptions, []);
  });
}
console.log('Rust ProgressBar: full theme clock, easing, drawn reversal, same-target retention and reduced motion under both pointers');
