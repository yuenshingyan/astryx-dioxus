import {readFile} from 'node:fs/promises';

// Load the production ES-module graph into the browser without a test server.
// Only relative import URLs change; implementations and assertions stay intact.
export async function moduleUrl(url, copy = '') {
  const source = await readFile(url, 'utf8');
  const imports = [...source.matchAll(/from\s+(['"])(\.{1,2}\/[^'"]+)\1/g)];
  let body = source;
  for (const match of imports.reverse()) {
    const dependency = await moduleUrl(new URL(match[2], url), copy);
    body = body.slice(0, match.index) + `from ${JSON.stringify(dependency)}` +
      body.slice(match.index + match[0].length);
  }
  return `data:text/javascript;base64,${Buffer.from(`${body}\n// copy: ${copy}\n`).toString('base64')}`;
}
