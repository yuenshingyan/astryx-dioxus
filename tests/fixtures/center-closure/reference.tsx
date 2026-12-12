// Build this from apps/docsite/ in a clean checkout of the upstream pin.
import {execFileSync} from 'node:child_process';
import {readFileSync} from 'node:fs';

import {renderToStaticMarkup} from 'react-dom/server';
import {Theme} from '@astryxdesign/core/theme';
import {neutralTheme} from '@astryxdesign/theme-neutral/built';

import CenterHorizontal from '../../packages/cli/assets/templates/blocks/components/Center/CenterHorizontal';
import CenterInsideACard from '../../packages/cli/assets/templates/blocks/components/Center/CenterInsideACard';
import CenterShowcase from '../../packages/cli/assets/templates/blocks/components/Center/CenterShowcase';

const pin = '476a3153417dbf75c565f7df05b0784e94ddd59e';
const revision = execFileSync('git', ['rev-parse', 'HEAD'], {encoding: 'utf8'}).trim();
if (revision !== pin) throw new Error(`Expected upstream ${pin}, found ${revision}`);
execFileSync('git', ['diff', '--quiet', 'HEAD', '--']);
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
    <div data-center-reference="CenterHorizontal"><CenterHorizontal /></div>
    <div data-center-reference="CenterInsideACard"><CenterInsideACard /></div>
    <div data-center-reference="CenterShowcase"><CenterShowcase /></div>
  </Theme>,
);
console.log(`<!doctype html><html lang="en"><head><meta charset="utf-8">
<meta name="astryx-source" content="${pin}">
<style>${css}
@font-face {font-family:Figtree;src:url('data:font/woff2;base64,${font}') format('woff2');font-style:normal;font-weight:300 900;}
</style></head><body>${html}</body></html>`);
