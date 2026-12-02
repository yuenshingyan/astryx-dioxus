// Run from packages/themes/neutral in the pinned upstream source tree.
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {gzipSync} from 'node:zlib';
import {renderToStaticMarkup} from 'react-dom/server';
import {Avatar} from '@astryxdesign/core/Avatar';
import {TypeaheadItem} from '@astryxdesign/core/Typeahead';
import {Theme} from '@astryxdesign/core/theme';
import {neutralTheme} from '@astryxdesign/theme-neutral/built';

const pin = '476a3153417dbf75c565f7df05b0784e94ddd59e';
for (const [name, expected] of [
  ['TypeaheadItemBasic', '7776cff7e7f4c7644c1128e816c4acf3b3d1955b'],
  ['TypeaheadItemShowcase', 'b61db9eaa7fb88b062e563dcddec98ac11128429'],
]) {
  const template = readFileSync(new URL(
    `../../cli/assets/templates/blocks/components/TypeaheadItem/${name}.tsx`, import.meta.url,
  ));
  const blob = createHash('sha1').update(`blob ${template.length}\0`).update(template).digest('hex');
  if (blob !== expected) throw new Error(`Unexpected ${name} template blob: ${blob}`);
}

// Server render the templates' renderItem recipes on their bootstrap data.
// The surrounding Typeahead, its popup, and Center are not part of this crop.
const people = [
  ['Alice Johnson', 'Engineer'],
  ['Bob Smith', 'Designer'],
  ['Charlie Brown', 'Product Manager'],
  ['Diana Prince', 'Data Scientist'],
].map(([label, role], index) => ({id: String(index + 1), label, auxiliaryData: {role}}));

const html = renderToStaticMarkup(
  <Theme theme={neutralTheme} mode="light">
    <div id="basic-reference">
      {people.slice(0, 3).map(item => (
        <TypeaheadItem key={item.id} item={item} description={item.auxiliaryData.role} />
      ))}
    </div>
    <div id="showcase-reference">
      {people.map(item => (
        <TypeaheadItem key={item.id} item={item} description={item.auxiliaryData.role}
          icon={<Avatar name={item.label} size="md" />} />
      ))}
    </div>
    <div id="disabled-reference">
      <TypeaheadItem item={{id: '3', label: 'Charlie Brown — Product Manager'}}
        icon={<Avatar name="Charlie Brown" />} description="Product management and planning"
        isDisabled dir="rtl" style={{width: 120}} />
    </div>
  </Theme>,
);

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
