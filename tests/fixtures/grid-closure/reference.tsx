// Run in packages/themes/neutral of meta/astryx at the pin below.
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {gzipSync} from 'node:zlib';
import {renderToStaticMarkup} from 'react-dom/server';
import {Theme} from '@astryxdesign/core/theme';
import {neutralTheme} from '@astryxdesign/theme-neutral/built';

import GridShowcase from '../../cli/assets/templates/blocks/components/Grid/GridShowcase';
import GridWithGridSpan from '../../cli/assets/templates/blocks/components/Grid/GridWithGridSpan';

const pin = '476a3153417dbf75c565f7df05b0784e94ddd59e';
for (const [path, expected] of [
  ['cli/assets/templates/blocks/components/Grid/GridShowcase.tsx', 'b7dcf15f83f30102e616255f2f2239c741281f06'],
  ['cli/assets/templates/blocks/components/Grid/GridWithGridSpan.tsx', '7135d5905a9e6d73e7d191664ef274e7e051dc93'],
  ['core/src/Grid/Grid.tsx', 'b9ec203c718fbee3868a5d164574b694989e0785'],
  ['core/src/Grid/GridSpan.tsx', '7c109c52923e91c4e306fe07faf4a260703fc2db'],
  ['core/src/theme/tokens.stylex.ts', 'ec6ecd40da08501602ad730274d028d79640a1c9'],
]) {
  const source = readFileSync(new URL(`../../${path}`, import.meta.url));
  const actual = createHash('sha1').update(`blob ${source.length}\0`).update(source).digest('hex');
  if (actual !== expected) throw new Error(`Unexpected pinned blob: ${path}: ${actual}`);
}
const font = readFileSync(process.argv[2]).toString('base64');
const css = [
  '@astryxdesign/core/reset.css',
  '@astryxdesign/core/astryx.css',
  '@astryxdesign/theme-neutral/theme.css',
].map(path => readFileSync(new URL(import.meta.resolve(path)), 'utf8')).join('\n');
const html = renderToStaticMarkup(
  <Theme theme={neutralTheme} mode="light">
    <div id="grid-fixed-reference"><GridShowcase /></div>
    <div id="grid-with-span-reference"><GridWithGridSpan /></div>
  </Theme>,
);
process.stdout.write(gzipSync(`<!doctype html><html lang="en"><head><meta charset="utf-8">
<meta name="astryx-source" content="${pin}">
<style>${css}
@font-face {font-family:Figtree;src:url('data:font/woff2;base64,${font}') format('woff2');font-style:normal;font-weight:300 900;}
</style></head><body>${html}</body></html>`, {level: 9}));
