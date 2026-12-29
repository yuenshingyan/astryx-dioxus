import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

const url = process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8297';
const root = "document.querySelector('#segmented-control-showcase + [role=radiogroup]')";
const near = (actual, expected, message) => assert.ok(Math.abs(actual - expected) < .1, `${message}: ${actual} vs ${expected}`);

for (const easing of ['cubic-bezier(.24,1,.4,1)', 'linear(0, .8 20%, 1)', 'steps(5, jump-end)', null]) {
  await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
    await send('Network.enable');
    await send('Network.setBlockedURLs', {urls:['https://*']});
    await send('Emulation.setTouchEmulationEnabled', {enabled:false});
    await send('Emulation.setEmulatedMedia', {features:[{name:'prefers-reduced-motion',value:'no-preference'}]});
    await send('Page.navigate', {url});
    await send('Page.bringToFront');
    await waitFor(`${root}?.hasAttribute('data-segmented-lens')`);
    await evaluate(`(() => {
      window.segmentGroup = ${root};
      window.segmentDestination = segmentGroup.children[1];
      // A carry can disable the property without erasing its timing longhands.
      segmentDestination.style.transitionProperty = 'none';
      segmentDestination.style.transitionDuration = ${JSON.stringify(easing === null ? '0s, 5s' : 'calc(300ms * 2), 5s')};
      segmentDestination.style.transitionTimingFunction = ${JSON.stringify((easing ?? 'linear') + ', step-start')};
      window.lensMove = () => segmentGroup.getAnimations({subtree:true}).find(animation => animation.transitionProperty === 'transform' && animation.effect.target === segmentGroup);
      segmentDestination.click();
    })()`);
    await waitFor("segmentDestination.getAttribute('aria-checked') === 'true'");
    if (easing === null) {
      assert.equal(await evaluate('!!lensMove()'), false, 'zero first duration is immediate, not a group-token fallback');
      assert.equal(await evaluate("segmentGroup.style.getPropertyValue('--_segmented-duration')"), '0ms');
    } else {
      await waitFor('!!lensMove()');
      const sample = await evaluate(`(() => {
        const animation = lensMove();
        animation.pause(); animation.currentTime = 0;
        const position = () => new DOMMatrixReadOnly(getComputedStyle(segmentGroup, '::before').transform).e;
        const start = position(); animation.currentTime = 300;
        const reference = new Animation(new KeyframeEffect(null, null, {duration:600,easing:${JSON.stringify(easing)},fill:'both'}));
        reference.currentTime = 300;
        return {duration:animation.effect.getTiming().duration,start,middle:position(),
          progress:reference.effect.getComputedTiming().progress,
          rootDuration:segmentGroup.style.getPropertyValue('--_segmented-duration')};
      })()`);
      assert.equal(sample.duration, 600, 'lens uses the first destination duration, not the second entry or group token');
      assert.equal(sample.rootDuration, '600ms');
      assert.ok(Math.abs(sample.start) > 1, 'selection actually moves the lens');
      near(sample.middle, sample.start * (1 - sample.progress), 'native lens follows the complete first easing function');
    }
    await send('Emulation.setTouchEmulationEnabled', {enabled:true,maxTouchPoints:1});
    await waitFor("matchMedia('(pointer: coarse)').matches && segmentGroup.style.getPropertyValue('--_segmented-duration') === '' && segmentGroup.style.getPropertyValue('--_segmented-easing') === ''");
    await send('Emulation.setTouchEmulationEnabled', {enabled:false});
    await send('Emulation.setEmulatedMedia', {features:[{name:'prefers-reduced-motion',value:'reduce'}]});
    await waitFor("matchMedia('(prefers-reduced-motion: reduce)').matches && segmentGroup.style.getPropertyValue('--_segmented-duration') === ''");
    assert.deepEqual(exceptions, []);
  });
}
console.log('Rust SegmentedControl: first destination transition, calculated duration, Bézier/linear()/steps(), zero duration and preference cleanup');
