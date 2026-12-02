// Run from apps/docsite in a clean, built upstream checkout. See README.md.
import {execFileSync} from 'node:child_process';
import {readFileSync} from 'node:fs';

import {createElement as el} from 'react';
import {renderToStaticMarkup} from 'react-dom/server';
import {CheckboxInput} from '@astryxdesign/core/CheckboxInput';
import {CheckboxIndicator} from '@astryxdesign/core/Indicator';
import {RadioList, RadioListItem} from '@astryxdesign/core/RadioList';
import {Theme, defineTheme, generateThemeCSS} from '@astryxdesign/core/theme';
import {neutralTheme} from '@astryxdesign/theme-neutral/built';

const pin = '476a3153417dbf75c565f7df05b0784e94ddd59e';
if (execFileSync('git', ['rev-parse', 'HEAD'], {encoding: 'utf8'}).trim() !== pin) {
  throw new Error(`Expected upstream revision ${pin}`);
}
execFileSync('git', ['diff', '--quiet', 'HEAD', '--']);
const {docs} = await import('../../packages/core/src/Indicator/Indicator.doc.mjs');
const {code} = docs.examples.find(example => example.label === 'Restyle an indicator (the common path)');
// Run the pinned declaration, not a copy of the port's CSS. Put it on the same Neutral base.
let brand;
new Function('defineTheme', code)(input => { brand = defineTheme({...input, extends: neutralTheme}); });
const {prose, component} = generateThemeCSS(brand);
const css = ['@astryxdesign/core/reset.css', '@astryxdesign/core/astryx.css', '@astryxdesign/theme-neutral/theme.css']
  .map(specifier => readFileSync(new URL(import.meta.resolve(specifier)), 'utf8')).join('\n');

const frame = (name, content) => el('div', {'data-ci-reference': name}, content);
const checkbox = (name, state, props = {}) => frame(name, el(CheckboxIndicator, {state, ...props}));
const html = renderToStaticMarkup(el(Theme, {theme: neutralTheme, mode: 'light'},
  checkbox('unchecked', 'unchecked'),
  checkbox('checked', 'checked'),
  checkbox('mixed', 'indeterminate', {size: 'sm'}),
  checkbox('disabled', 'unchecked', {isDisabled: true}),
  el(Theme, {theme: brand, mode: 'light'},
    checkbox('brand-unchecked', 'unchecked'),
    checkbox('brand-checked', 'checked'),
    checkbox('brand-disabled', 'checked', {isDisabled: true}),
    frame('brand-owner', el(CheckboxInput, {label: 'Include archived tasks', value: true})),
    frame('brand-disabled-owner', el(CheckboxInput, {label: 'Include assigned tasks', value: true, isDisabled: true})),
    frame('brand-radio', el(RadioList, {label: 'Notification method', value: 'email', onChange() {}},
      el(RadioListItem, {label: 'Email', value: 'email'}),
      el(RadioListItem, {label: 'SMS', value: 'sms'}))),
  ),
));
process.stdout.write(`<!doctype html><html lang="en" data-theme="light"><head><meta charset="utf-8">
<meta name="astryx-source" content="${pin}"><style>
@layer reset, astryx-base, astryx-theme;
${css}
@layer reset { ${prose} }
@layer astryx-theme { ${component} }
</style></head><body>${html}</body></html>`);
