// Node-only regression for the actual browser suite's coordinate measurement.
// This does not substitute for the coordinator's CDP gesture assertions.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';

const source = readFileSync(new URL('../../slider.browser.mjs', import.meta.url), 'utf8');
const helper = source.slice(source.indexOf('  const point ='), source.indexOf('  const shift ='));
let frame = 0;
let scrollOptions;
const target = {
  scrollIntoView(options) { scrollOptions = options; },
  getBoundingClientRect() {
    return {x: Math.min(frame, 15), y: 40, width: 20, height: 20};
  },
};
const evaluate = async expression => Function('target', 'requestAnimationFrame', `return ${expression}`)(
  target, callback => { frame++; callback(frame * 16); },
);
const point = Function('evaluate', `${helper}; return point;`)(evaluate);
assert.deepEqual(await point('target'), {x: 25, y: 50});
assert.equal(frame, 25, 'must not return a moving wheel-scroll coordinate');
assert.deepEqual(scrollOptions, {block: 'center', behavior: 'instant'});
frame = 0;
target.getBoundingClientRect = () => ({x: frame, y: 40, width: 20, height: 20});
await assert.rejects(point('target'), /Slider pointer target did not settle/);
assert.equal(frame, 300, 'unstable geometry must fail within the bounded wait');
console.log('Slider pointer geometry: moving target settles; continuous movement fails within the bound');
