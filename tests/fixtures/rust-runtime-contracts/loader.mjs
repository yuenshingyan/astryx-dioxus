import {readFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';

let instance = 0;
const modules = new Map();

// Dioxus adds an automatic web fetch to wasm-bindgen output. Serve only that
// test artifact from disk; keep its Rust module and generated bindings unchanged.
export async function loadProbe(glue = process.env.MOTION_CONTRACT_PROBE_JS) {
  if (!glue) {
    throw new Error('Set MOTION_CONTRACT_PROBE_JS to the generated web wasm-bindgen .js file');
  }
  const url = pathToFileURL(resolve(glue));
  const binaryPath = glue === process.env.MOTION_CONTRACT_PROBE_RELEASE_JS
    ? process.env.MOTION_CONTRACT_PROBE_RELEASE_WASM
    : process.env.MOTION_CONTRACT_PROBE_WASM;
  const binary = binaryPath
    ? pathToFileURL(resolve(binaryPath))
    : new URL(url.href.replace(/\.js$/, '_bg.wasm'));
  if (!modules.has(binary.href)) {
    const bytes = readFile(binary);
    modules.set(binary.href, {bytes, compiled: bytes.then(data => WebAssembly.compile(data))});
  }
  const artifact = modules.get(binary.href);
  url.searchParams.set('instance', ++instance);
  const originalFetch = globalThis.fetch;
  globalThis.fetch = (input, options) => {
    const requested = typeof input === 'string' ? input : input.url ?? input.href;
    if (requested?.endsWith('.wasm')) {
      return artifact.bytes.then(bytes => new Response(bytes, {
        headers: {'Content-Type': 'application/wasm'},
      }));
    }
    return originalFetch(input, options);
  };
  try {
    const wasm = await import(url.href);
    await wasm.default({module_or_path: await artifact.compiled});
    return wasm;
  } finally {
    globalThis.fetch = originalFetch;
  }
}

export const probe = await loadProbe();
