// Build from packages/themes/neutral in the pinned upstream source tree.
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {gzipSync} from 'node:zlib';
import {renderToStaticMarkup} from 'react-dom/server';
import {Theme} from '@astryxdesign/core/theme';
import {neutralTheme} from '@astryxdesign/theme-neutral/built';

import GridSpanColumns from '../../cli/assets/templates/blocks/components/GridSpan/GridSpanColumns';
import GridSpanShowcase from '../../cli/assets/templates/blocks/components/GridSpan/GridSpanShowcase';

const pin = '476a3153417dbf75c565f7df05b0784e94ddd59e';
for (const [name, expectedBlob] of [
  ['GridSpanColumns', '1e41033a5e8a6d4af9b8c905dff1b6a2b44b1213'],
  ['GridSpanShowcase', '6a6b245e1e02a5411e75d7373d88b33742083313'],
]) {
  const template = readFileSync(new URL(
    `../../cli/assets/templates/blocks/components/GridSpan/${name}.tsx`, import.meta.url,
  ));
  const blob = createHash('sha1').update(`blob ${template.length}\0`).update(template).digest('hex');
  if (blob !== expectedBlob) throw new Error(`Unexpected ${name} template blob: ${blob}`);
}
const fontFile = process.argv[2];
if (!fontFile) throw new Error('Supply the path to assets/fonts/Figtree-latin.woff2');
const font = readFileSync(fontFile).toString('base64');
const css = [
  '@astryxdesign/core/reset.css',
  '@astryxdesign/core/astryx.css',
  '@astryxdesign/theme-neutral/theme.css',
].map(path => readFileSync(new URL(import.meta.resolve(path)), 'utf8')).join('\n');

const html = renderToStaticMarkup(
  <Theme theme={neutralTheme} mode="light">
    <div id="grid-span-columns-reference"><GridSpanColumns /></div>
    <div id="grid-span-showcase-reference"><GridSpanShowcase /></div>
  </Theme>,
);
process.stdout.write(gzipSync(`<!doctype html><html lang="en"><head><meta charset="utf-8">
<meta name="astryx-source" content="${pin}">
<style>${css}
@font-face {font-family:Figtree;src:url('data:font/woff2;base64,${font}') format('woff2');font-style:normal;font-weight:300 900;}
</style></head><body>${html}</body></html>`, {level: 9}));
