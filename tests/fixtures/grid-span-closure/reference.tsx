// Build from packages/themes/neutral in the pinned upstream source tree.
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {gzipSync} from 'node:zlib';
import {renderToStaticMarkup} from 'react-dom/server';
import {Theme} from '@astryxdesign/core/theme';
import {neutralTheme} from '@astryxdesign/theme-neutral/built';

import GridSpanColumns from '../../cli/assets/templates/blocks/components/GridSpan/GridSpanColumns';

const pin = '476a3153417dbf75c565f7df05b0784e94ddd59e';
const templateBlob = '1e41033a5e8a6d4af9b8c905dff1b6a2b44b1213';
const template = readFileSync(new URL(
  '../../cli/assets/templates/blocks/components/GridSpan/GridSpanColumns.tsx', import.meta.url,
));
const blob = createHash('sha1').update(`blob ${template.length}\0`).update(template).digest('hex');
if (blob !== templateBlob) throw new Error(`Unexpected GridSpanColumns template blob: ${blob}`);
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
  </Theme>,
);
process.stdout.write(gzipSync(`<!doctype html><html lang="en"><head><meta charset="utf-8">
<meta name="astryx-source" content="${pin}">
<style>${css}
@font-face {font-family:Figtree;src:url('data:font/woff2;base64,${font}') format('woff2');font-style:normal;font-weight:300 900;}
</style></head><body>${html}</body></html>`, {level: 9}));
