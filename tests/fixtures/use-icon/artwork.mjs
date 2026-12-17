import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';

const provenance = JSON.parse(readFileSync(new URL('./heroicons-provenance.json',import.meta.url),'utf8'));
assert.equal(provenance.package,'@heroicons/react');assert.equal(provenance.version,'2.2.0');
export const heroiconTrees = provenance.files.map(file=>{
 const source=readFileSync(new URL('./'+file.fixture.split('/').at(-1),import.meta.url),'utf8');
 assert.equal(createHash('sha256').update(source).digest('hex'),file.sha256);
 const paths=[...source.matchAll(/React\.createElement\("path",\s*(\{[\s\S]*?\})\)/g)].map(m=>{
  const attrs=JSON.parse(m[1].replace(/\b(fillRule|clipRule|d):/g,'"$1":'));
  return{tag:'path',attrs:Object.fromEntries(Object.entries(attrs).map(([name,value])=>[({fillRule:'fill-rule',clipRule:'clip-rule'}[name]??name),value]).sort(([a],[b])=>a.localeCompare(b))),children:[]};
 });assert.equal(paths.length,1,file.path);
 return{tag:'svg',attrs:Object.fromEntries(Object.entries({xmlns:'http://www.w3.org/2000/svg',viewBox:'0 0 24 24',fill:'currentColor','aria-hidden':'true','data-slot':'icon',width:'1em',height:'1em'}).sort(([a],[b])=>a.localeCompare(b))),children:paths};
});
