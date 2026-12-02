// Run from this project with Node 22+: node <this file> <upstream Git checkout>.
// Read only the pinned objects, and execute the server-safe default resolver
// without loading React or the StyleX registration side effects.
import {execFileSync} from 'node:child_process';
import {stripTypeScriptTypes} from 'node:module';
import {runInNewContext} from 'node:vm';

const checkout = process.argv[2];
if (!checkout) throw new Error('Pass a Meta Astryx Git checkout containing the pinned revision');
const pin = '476a3153417dbf75c565f7df05b0784e94ddd59e';
const read = file => execFileSync('git', ['-C', checkout, 'show', `${pin}:packages/core/src/${file}`], {
  encoding: 'utf8',
});
const defaults = Object.assign({}, ...[
  'theme/tokens.stylex.ts', 'theme/syntax/tokens.ts', 'theme/domainTokens/dataTokens.ts',
].flatMap(file => [...read(file).matchAll(/export const \w+Defaults = \{([\s\S]*?)\} as const;/g)]
  .map(([, entries]) => runInNewContext(`({${entries}})`))));
const source = file => stripTypeScriptTypes(read(file)
  .replace(/^import\s+[^;]+;\n/gm, '').replace(/^export /gm, ''));
const resolve = runInNewContext([
  source('utils/color.ts'), source('theme/tokenReferences.ts'), source('theme/tokens.ts'), 'resolveThemeTokens',
].join('\n'), {tokenDefaults: defaults});
for (const mode of ['light', 'dark']) {
  const map = resolve(null, {mode});
  const text = Object.keys(map).sort().map(key => `${key}\t${map[key]}\n`).join('');
  let hash = 0xcbf29ce484222325n;
  for (const byte of Buffer.from(text)) hash = BigInt.asUintN(64, (hash ^ BigInt(byte)) * 0x100000001b3n);
  console.log(mode, Object.keys(map).length, hash.toString(16));
}
