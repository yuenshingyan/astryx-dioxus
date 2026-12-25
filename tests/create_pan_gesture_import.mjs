import assert from 'node:assert/strict';

// The standalone probe links the public Rust factory but does not attach it.
// Import must remain safe where neither DOM nor media queries exist.
const touched = [];
const saved = new Map();
for (const name of ['document', 'matchMedia']) {
  saved.set(name, Object.getOwnPropertyDescriptor(globalThis, name));
  Object.defineProperty(globalThis, name, {
    configurable: true,
    get() { touched.push(name); throw new Error(`Unexpected ${name} access during pan import`); },
  });
}
try {
  const {probe} = await import('./fixtures/rust-runtime-contracts/loader.mjs');
  assert.equal(typeof probe.ProbePan, 'function');
  assert.deepEqual(touched, []);
  console.log('create_pan_gesture: WASM factory import performs no DOM or media-query work');
} finally {
  for (const [name, descriptor] of saved) {
    if (descriptor) Object.defineProperty(globalThis, name, descriptor);
    else delete globalThis[name];
  }
}
