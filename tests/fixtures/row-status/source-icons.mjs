import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';

// Source-derived structure, not an independently executed React paint reference.
const source = readFileSync(new URL('./default-icons.tsx', import.meta.url), 'utf8');
assert.equal(createHash('sha256').update(source).digest('hex'), 'ec00704fc18c28c4d3e31bb65891ed5439f042818aab9b3959dabd71f38698f3');
const attributeName = name => ({strokeWidth:'stroke-width',strokeLinecap:'stroke-linecap',strokeLinejoin:'stroke-linejoin',fillRule:'fill-rule',clipRule:'clip-rule'}[name] ?? name);
const presets = {};
for (const name of ['svgProps','solidSvgProps']) {
 const block = source.match(new RegExp(`const ${name} = \\{([\\s\\S]*?)\\};`));assert.ok(block,name);
 const pairs = [...block[1].matchAll(/(?:'([^']+)'|(\w+)):\s*(?:'([^']*)'|(true|false)|(\d+(?:\.\d+)?))(?: as const)?,/g)];
 assert.ok(pairs.length>=6,name+' complete source attrs');
 presets[name] = pairs.map(m=>`${attributeName(m[1]??m[2])}="${m[3]??m[4]??m[5]}"`).join(' ');
}
export const sourceIconXml = Object.fromEntries([...source.matchAll(/^\s*(?:(\w+)|'([^']+)'):\s*\(\s*(<svg[\s\S]*?<\/svg>)\s*\),/gm)].map(m=>{
 let xml=m[3].replace(/\{\.\.\.(svgProps|solidSvgProps)\}/g,(_,name)=>presets[name]).replace(/\b(strokeWidth|strokeLinecap|strokeLinejoin|fillRule|clipRule)=/g,(_,name)=>attributeName(name)+'=').replace(/=\{(\d+(?:\.\d+)?)\}/g,'="$1"');
 // JSX explicit attributes after a spread override that spread (menu uses 2).
 xml=xml.replace(/^<svg\s+([^>]*)>/,(_,attributes)=>'<svg '+Object.entries(Object.fromEntries([...attributes.matchAll(/([\w:-]+)="([^"]*)"/g)].map(a=>[a[1],a[2]]))).map(([key,value])=>`${key}="${value}"`).join(' ')+'>');
 assert.ok(!xml.includes('{'), 'only audited literal JSX attributes: '+(m[1]??m[2]));
 return [m[1]??m[2],xml];
}));
assert.equal(Object.keys(sourceIconXml).length,30);
export const svgTreeFunction = `(element)=>({tag:element.localName,attrs:Object.fromEntries(Array.from(element.attributes,a=>[a.name,a.value]).sort(([a],[b])=>a.localeCompare(b))),children:Array.from(element.children,child=>tree(child))})`;
