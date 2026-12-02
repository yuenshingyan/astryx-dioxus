// Run from packages/themes/neutral in the pinned upstream tree.
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {gzipSync} from 'node:zlib';
import {renderToStaticMarkup} from 'react-dom/server';
import {Theme} from '@astryxdesign/core/theme';
import {neutralTheme} from '@astryxdesign/theme-neutral/built';

import StackItemFill from '../../cli/assets/templates/blocks/components/StackItem/StackItemFill';
import StackItemShowcase from '../../cli/assets/templates/blocks/components/StackItem/StackItemShowcase';

const pin = '476a3153417dbf75c565f7df05b0784e94ddd59e';
for (const [name, expected] of [
  ['StackItemFill', '4cca4cf1853b2cdbe0f6d7f9a8ba4cab73ca3894'],
  ['StackItemShowcase', '027a116639cb76ade8320969212752730dfe103b'],
]) {
  const source = readFileSync(new URL(`../../cli/assets/templates/blocks/components/StackItem/${name}.tsx`, import.meta.url));
  const blob = createHash('sha1').update(`blob ${source.length}\0`).update(source).digest('hex');
  if (blob !== expected) throw new Error(`${name}: unexpected template blob ${blob}`);
}
const fontFile = process.argv[2];
if (!fontFile) throw new Error('Supply the path to assets/fonts/Figtree-latin.woff2');
const font = readFileSync(fontFile);
const fontHash = createHash('sha256').update(font).digest('hex');
const css = [
  '@astryxdesign/core/reset.css',
  '@astryxdesign/core/astryx.css',
  '@astryxdesign/theme-neutral/theme.css',
].map(path => readFileSync(new URL(import.meta.resolve(path)), 'utf8')).join('\n');

const html = renderToStaticMarkup(
  <Theme theme={neutralTheme} mode="light">
    <div id="stack-item-reference">
      <div id="ref-stack-item-fill"><StackItemFill /></div>
      <div id="ref-stack-item-showcase"><StackItemShowcase /></div>
    </div>
  </Theme>,
);
process.stdout.write(gzipSync(`<!doctype html><html lang="en"><head><meta charset="utf-8">
<meta name="astryx-source" content="${pin}">
<meta name="figtree-sha256" content="${fontHash}">
<style>${css}
@font-face {font-family:Figtree;src:url('data:font/woff2;base64,${font.toString('base64')}') format('woff2');font-style:normal;font-weight:300 900;}
</style></head><body>${html}</body></html>`, {level: 9}));
