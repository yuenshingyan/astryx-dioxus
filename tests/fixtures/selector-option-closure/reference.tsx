// Run from packages/cli in the pinned upstream source tree.
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {gzipSync} from 'node:zlib';
import {renderToStaticMarkup} from 'react-dom/server';
import {Theme} from '@astryxdesign/core/theme';
import {neutralTheme} from '@astryxdesign/theme-neutral/built';
import SelectorOptionShowcase from './assets/templates/blocks/components/SelectorOption/SelectorOptionShowcase';

const pin = '476a3153417dbf75c565f7df05b0784e94ddd59e';
const source = readFileSync(new URL(
  './assets/templates/blocks/components/SelectorOption/SelectorOptionShowcase.tsx', import.meta.url,
));
const blob = createHash('sha1').update(`blob ${source.length}\0`).update(source).digest('hex');
if (blob !== 'f881bde1ab9771414145d77538c6fa79e15b3249') throw new Error(`Unexpected template blob: ${blob}`);

function ShowcaseRows() {
  // Use the original template's data and renderOption callback; only the
  // popup's owning Selector is replaced by the capture frame.
  const {options, renderOption} = SelectorOptionShowcase().props;
  return <div id="selector-option-reference">{options.map(option => (
    <div key={option.value}>{renderOption(option)}</div>
  ))}</div>;
}

const html = renderToStaticMarkup(<Theme theme={neutralTheme} mode="light"><ShowcaseRows /></Theme>);
const css = [
  '@astryxdesign/core/reset.css',
  '@astryxdesign/core/astryx.css',
  '@astryxdesign/theme-neutral/theme.css',
].map(path => readFileSync(new URL(import.meta.resolve(path)), 'utf8')).join('\n');
const fontFile = process.argv[2];
if (!fontFile) throw new Error('Supply the path to assets/fonts/Figtree-latin.woff2');
const font = readFileSync(fontFile).toString('base64');
process.stdout.write(gzipSync(`<!doctype html><html lang="en"><head><meta charset="utf-8">
<meta name="astryx-source" content="${pin}">
<style>${css}
@font-face {font-family:Figtree;src:url('data:font/woff2;base64,${font}') format('woff2');font-style:normal;font-weight:300 900;}
</style></head><body>${html}</body></html>`, {level: 9}));
