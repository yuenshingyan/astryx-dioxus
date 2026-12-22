import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import vm from 'node:vm';
const source=readFileSync(new URL('../../../src/resizable/resizable_model_storage.js',import.meta.url),'utf8').replaceAll('export function','function');
const corpusBytes=readFileSync(new URL('./storage-corpus.json',import.meta.url));
const provenance=JSON.parse(readFileSync(new URL('./source.json',import.meta.url),'utf8'));
assert.equal(createHash('sha256').update(corpusBytes).digest('hex'),provenance.storage_corpus_sha256);
const corpus=JSON.parse(corpusBytes.toString('utf8'));
let raw=null,throwsRead=false,throwsWrite=false;const writes=[];
const realm=vm.createContext({window:{localStorage:{
  getItem(key){assert.equal(key,'astryx-resizable:contract');if(throwsRead)throw Error('blocked read');return raw;},
  setItem(key,value){if(throwsWrite)throw Error('quota');writes.push({key,value});},
}}});vm.runInContext(source,realm);
for(const test of corpus.cases){raw=test.raw;const encoded=vm.runInContext('loadResizableState("contract")',realm);let actual=null;if(encoded!=null){const [size,collapsed]=encoded.split('|');actual={size:size===''?null:Number(size),isCollapsed:collapsed==='u'?null:collapsed==='1'};}assert.deepEqual(actual,test.expected,String(test.raw));}
throwsRead=true;assert.equal(vm.runInContext('loadResizableState("contract")',realm),null);
vm.runInContext('persistResizableState("contract",320,true)',realm);
assert.deepEqual(writes,[{key:'astryx-resizable:contract',value:'{"size":320,"isCollapsed":true}'}]);
throwsWrite=true;assert.doesNotThrow(()=>vm.runInContext('persistResizableState("contract",360,false)',realm));
console.log('Resizable storage production-JS: all17 actual original-model cases, source prefix/current encoding, blocked read and failed write passed.');
