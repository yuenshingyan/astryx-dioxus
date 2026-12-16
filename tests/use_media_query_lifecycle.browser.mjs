import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

const viewport = 'screen and (min-width: 48rem)';
const wider = 'screen and (min-width: 80rem)';
const dark = '(prefers-color-scheme: dark)';
const reduce = '(prefers-reduced-motion: reduce)';
const arbitrary = 'screen and (width >= 70rem), print';
const url = process.env.USE_MEDIA_QUERY_URL;
assert.ok(url, 'The isolated compiled media_query example URL is required.');

await withTarget(async ({browser,send,evaluate,waitFor,exceptions}) => {
  console.log(`useMediaQuery lifecycle engine: ${browser.Browser}`);
  const byId = name => `document.getElementById('use-media-query-${name}')`;
  const direction = `${byId('layout')}?.dataset.direction`;
  const color = `${byId('color')}?.textContent`;
  const motion = `${byId('motion')}?.textContent`;
  const resize = width => send('Emulation.setDeviceMetricsOverride',{width,height:900,deviceScaleFactor:1,mobile:false});
  const frames = () => evaluate('new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)))');
  const first = () => evaluate(`(() => {const d=${byId('demo')}.dataset;return [d.firstWidth,d.firstColor,d.firstMotion];})()`);
  const live = query => evaluate(`mediaProbe.lists.filter(entry=>entry.query===${JSON.stringify(query)}).reduce((count,entry)=>count+entry.live.size,0)`);
  const entries = query => evaluate(`mediaProbe.lists.filter(entry=>entry.query===${JSON.stringify(query)}).length`);
  await send('Network.enable');
  await send('Network.setBlockedURLs',{urls:['https://*']});
  await resize(1400);
  await send('Emulation.setEmulatedMedia',{media:'screen',features:[{name:'prefers-color-scheme',value:'dark'},{name:'prefers-reduced-motion',value:'reduce'}]});
  await send('Page.addScriptToEvaluateOnNewDocument',{source:`(() => {
    const native = window.matchMedia.bind(window);
    window.mediaProbe = {lists:[],reads:[]};
    window.matchMedia = query => {
      const list = native(query);
      const entry = {query,list,live:new Set(),callbacks:[]};
      mediaProbe.lists.push(entry);
      const demo = document.getElementById('use-media-query-demo');
      const layout = document.getElementById('use-media-query-layout');
      mediaProbe.reads.push({query,matches:list.matches,direction:layout?.dataset.direction,current:demo?.dataset.widthMatch,
        secondary:document.getElementById('use-media-query-secondary')?.dataset.matches,
        first:demo?[demo.dataset.firstWidth,demo.dataset.firstColor,demo.dataset.firstMotion]:null});
      const add = list.addEventListener.bind(list), remove = list.removeEventListener.bind(list);
      list.addEventListener = (type,listener,options) => {if(type==='change'){entry.live.add(listener);entry.callbacks.push(listener);}add(type,listener,options);};
      list.removeEventListener = (type,listener,options) => {if(type==='change')entry.live.delete(listener);remove(type,listener,options);};
      return list;
    };
  })()`});
  await send('Page.navigate',{url});
  await waitFor(`${direction}==='horizontal' && ${color}==='Dark' && ${motion}==='Reduce'`);
  assert.deepEqual(await first(),['false','false','false'],'all three initial native environments match, but every first hook return is false');
  const firstRead = await evaluate(`mediaProbe.reads.find(entry=>entry.query===${JSON.stringify(viewport)})`);
  assert.equal(firstRead.matches,true);
  assert.equal(firstRead.direction,'vertical');
  assert.equal(firstRead.current,'false');
  for (const query of [viewport,dark,reduce]) { assert.equal(await live(query),1); assert.equal(await entries(query),1); }

  await evaluate(`${byId('reader-toggle')}.click()`);
  await waitFor(`${byId('secondary')}?.dataset.matches==='true'`);
  assert.equal(await evaluate(`${byId('secondary')}.dataset.firstMatch`),'false','a new consumer of an already-matching shared watch also starts false');
  assert.equal(await entries(viewport),1);
  assert.equal(await live(viewport),1,'two compiled consumers share one native listener');
  await evaluate(`${byId('breakpoint')}.click()`);
  await waitFor(`${byId('breakpoint')}.getAttribute('aria-pressed')==='true' && ${direction}==='horizontal' && mediaProbe.lists.some(entry=>entry.query===${JSON.stringify(wider)})`);
  const replacement = await evaluate(`mediaProbe.reads.find(entry=>entry.query===${JSON.stringify(wider)})`);
  assert.equal(replacement.matches,true);
  assert.equal(replacement.current,'false','query replacement must not render its previous matching answer');
  assert.equal(await live(viewport),1,'secondary reader retains the previous query');
  assert.equal(await live(wider),1);
  await resize(600);
  await waitFor(`${direction}==='vertical' && ${byId('secondary')}.dataset.matches==='false'`);
  await resize(1000);
  await waitFor(`${direction}==='vertical' && ${byId('secondary')}.dataset.matches==='true'`);
  await resize(1400);
  await waitFor(`${direction}==='horizontal'`);
  await evaluate(`${byId('reader-toggle')}.click()`);
  await waitFor(`${byId('secondary')}===null && mediaProbe.lists.filter(entry=>entry.query===${JSON.stringify(viewport)}).every(entry=>entry.live.size===0)`);
  // Explicit queued-callback simulation, not a trusted native event: a removed
  // listener must not call a dropped WASM closure or overwrite the new query.
  await evaluate(`mediaProbe.lists.filter(entry=>entry.query===${JSON.stringify(viewport)}).forEach(entry=>entry.callbacks.forEach(callback=>callback({matches:entry.list.matches})))`);
  await frames();
  assert.equal(await evaluate(direction),'horizontal');
  await evaluate(`${byId('breakpoint')}.click()`);
  await waitFor(`${byId('breakpoint')}.getAttribute('aria-pressed')==='false' && ${direction}==='horizontal' && mediaProbe.lists.filter(entry=>entry.query===${JSON.stringify(viewport)}).length===2`);
  assert.equal(await live(wider),0);
  assert.equal(await evaluate(`mediaProbe.reads.filter(entry=>entry.query===${JSON.stringify(viewport)}).at(-1).current`),'false');
  await evaluate(`${byId('secondary-query')}.focus();${byId('secondary-query')}.select()`);
  await send('Input.insertText',{text:arbitrary});
  await evaluate(`${byId('reader-toggle')}.click()`);
  await waitFor(`${byId('secondary')}?.dataset.query===${JSON.stringify(arbitrary)} && ${byId('secondary')}.dataset.matches==='true'`);
  assert.equal(await entries(arbitrary),1,'the exact caller-supplied CSS string reaches native matchMedia through the Rust hook');
  assert.equal(await evaluate(`mediaProbe.reads.find(entry=>entry.query===${JSON.stringify(arbitrary)}).secondary`),'false');
  await resize(900);
  await waitFor(`${direction}==='horizontal' && ${byId('secondary')}.dataset.matches==='false'`);
  await resize(1400);
  await waitFor(`${byId('secondary')}.dataset.matches==='true'`);
  await evaluate(`${byId('secondary-query')}.focus();${byId('secondary-query')}.select()`);
  await send('Input.insertText',{text:'not all'});
  await waitFor(`${byId('secondary')}.dataset.query==='not all' && ${byId('secondary')}.dataset.matches==='false' && mediaProbe.lists.filter(entry=>entry.query===${JSON.stringify(arbitrary)}).every(entry=>entry.live.size===0)`);
  assert.equal(await entries('not all'),1);
  assert.equal(await evaluate(direction),'horizontal');
  await evaluate(`${byId('reader-toggle')}.click()`);
  await waitFor(`${byId('secondary')}===null`);
  assert.equal(await live('not all'),0);
  await evaluate(`${byId('secondary-query')}.focus();${byId('secondary-query')}.select()`);
  await send('Input.insertText',{text:viewport});
  await evaluate(`${byId('reader-toggle')}.click()`);
  await waitFor(`${byId('secondary')}?.dataset.matches==='true'`);
  assert.equal(await live(viewport),1,'whole-parent teardown now owns two readers of the same query');
  await evaluate(`${byId('mount')}.click()`);
  await waitFor(`${byId('demo')}===null && mediaProbe.lists.every(entry=>entry.live.size===0)`);
  await evaluate('window.removedMediaCallbacks=mediaProbe.lists.flatMap(entry=>entry.callbacks);removedMediaCallbacks.forEach(callback=>callback({matches:true}))');
  await evaluate(`${byId('mount')}.click()`);
  await waitFor(`${direction}==='horizontal' && ${color}==='Dark' && ${motion}==='Reduce'`);
  assert.deepEqual(await first(),['false','false','false']);
  await frames();
  const settledRenders = await evaluate(`Number(${byId('demo')}.dataset.renders)`);
  await evaluate('removedMediaCallbacks.forEach(callback=>callback({matches:false}))');
  await frames();
  assert.equal(await evaluate(direction),'horizontal');
  assert.equal(await evaluate(`Number(${byId('demo')}.dataset.renders)`),settledRenders,'removed callbacks must not notify even a same-query remounted consumer');
  for (const query of [viewport,dark,reduce]) assert.equal(await live(query),1);
  await evaluate(`${byId('mount')}.click()`);
  await waitFor(`${byId('demo')}===null && mediaProbe.lists.every(entry=>entry.live.size===0)`);
  assert.deepEqual(exceptions,[]);

  // A fresh minimal document isolates the hook from unrelated showcase users
  // of matchMedia. The same real compiled consumer runs without the API.
  await send('Page.addScriptToEvaluateOnNewDocument',{source:'window.matchMedia=undefined;'});
  await send('Page.navigate',{url});
  await waitFor(`${byId('demo')} && Number(${byId('demo')}.dataset.renders)>1`);
  assert.deepEqual(await first(),['false','false','false']);
  assert.equal(await evaluate(direction),'vertical');
  assert.equal(await evaluate(color),'No dark match');
  assert.equal(await evaluate(motion),'No reduce match');
  assert.equal(await evaluate('mediaProbe.lists.length'),0);
  const before = await evaluate(`Number(${byId('demo')}.dataset.renders)`);
  await evaluate(`${byId('breakpoint')}.click()`);
  await waitFor(`${byId('breakpoint')}.getAttribute('aria-pressed')==='true' && Number(${byId('demo')}.dataset.renders)>${before+1}`);
  assert.equal(await evaluate(direction),'vertical');
  await evaluate(`${byId('reader-toggle')}.click()`);
  await waitFor(`${byId('secondary')}?.dataset.matches==='false'`);
  await evaluate(`${byId('mount')}.click()`);
  await waitFor(`${byId('demo')}===null`);
  await evaluate(`${byId('mount')}.click()`);
  await waitFor(`${byId('demo')} && Number(${byId('demo')}.dataset.renders)>1`);
  assert.equal(await evaluate(direction),'vertical');
  assert.equal(await evaluate(color),'No dark match');
  assert.equal(await evaluate(motion),'No reduce match');
  assert.equal(await evaluate('mediaProbe.lists.length'),0);
  assert.deepEqual(exceptions,[]);
  console.log('useMediaQuery compiled lifecycle: initially matching first-false, shared listeners, query replacement, queued stale callbacks, final cleanup/remount and missing matchMedia passed');
});
