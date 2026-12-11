// Run inside apps/docsite of the clean, built pinned upstream checkout.
import {execFileSync} from 'node:child_process';
import {readFileSync} from 'node:fs';
import {createElement as el} from 'react';
import {renderToStaticMarkup} from 'react-dom/server';
import {CheckboxInput} from '@astryxdesign/core/CheckboxInput';
import {Theme} from '@astryxdesign/core/theme';
import {neutralTheme} from '@astryxdesign/theme-neutral/built';

const pin = '476a3153417dbf75c565f7df05b0784e94ddd59e';
if (execFileSync('git', ['rev-parse', 'HEAD'], {encoding: 'utf8'}).trim() !== pin) {
  throw new Error(`Expected upstream ${pin}`);
}
execFileSync('git', ['diff', '--quiet', 'HEAD', '--']);
const css = ['@astryxdesign/core/reset.css', '@astryxdesign/core/astryx.css', '@astryxdesign/theme-neutral/theme.css']
  .map(specifier => readFileSync(new URL(import.meta.resolve(specifier)), 'utf8')).join('\n');
const cases = [
  ['sm-control', {label: 'Sync preferences', value: 'indeterminate', size: 'sm'}],
  ['on', {label: 'Checked', description: 'Initially on.', value: true}],
  ['off', {label: 'Unchecked', description: 'Initially off.', value: false}],
  ['mixed', {label: 'Indeterminate', description: 'Initially a partial selection. Activate to check it.', value: 'indeterminate'}],
  ['readonly', {label: 'Keep local preferences', value: true, isReadOnly: true}],
  ['disabled', {label: 'Disabled', description: 'This checkbox cannot be changed.', value: false, isDisabled: true, isRequired: true}],
];
const html = renderToStaticMarkup(el(Theme, {theme: neutralTheme, mode: 'light'},
  ...cases.map(([name, props]) => el('div', {'data-checkbox-reference': name}, el(CheckboxInput, props))),
));
process.stdout.write(`<!doctype html><html lang="en" data-theme="light"><head><meta charset="utf-8">
<meta name="astryx-source" content="${pin}"><style>
@layer reset, astryx-base, astryx-theme;
${css}
</style></head><body>${html}</body></html>`);
