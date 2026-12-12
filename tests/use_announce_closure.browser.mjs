// Offline metadata contract; no Chrome or service required.
import assert from 'node:assert/strict';
import {docs, docsDense} from './fixtures/use-announce-closure/useAnnounce.doc.mjs';
import {doc as block} from './fixtures/use-announce-closure/useAnnounceHookUsage.doc.mjs';

assert.equal(docs.name, 'useAnnounce');
for (const document of [docs, docsDense]) {
  assert.equal(Object.hasOwn(document, 'examples'), false, 'HookDoc has no named inline examples');
  assert.equal(Object.hasOwn(document, 'exampleFor'), false, 'HookDoc has no associated inline template metadata');
  assert.equal(Object.hasOwn(document.usage, 'examples'), false, 'usage has no named inline examples');
}
// Do not conflate the separate CLI block with an inline HookDoc example.
assert.equal(block.type, 'block');
assert.equal(block.exampleFor, 'useAnnounce', 'separate CLI template metadata does exist');
assert.equal(block.name, 'useAnnounce — Filter Result Count');
assert.equal(block.isReady, true);
assert.ok(docs.usage.description.includes('created empty on first use and stay mounted'));
assert.ok(docs.usage.description.includes('cleared a couple of seconds'));
assert.ok(docs.usage.bestPractices.some(({guidance, description}) =>
  guidance === false && description.includes('already visible and correctly labeled')));
console.log('useAnnounce pinned inline-example and separate-block metadata contracts passed');
