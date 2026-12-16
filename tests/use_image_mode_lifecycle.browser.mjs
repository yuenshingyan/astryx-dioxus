import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

const url=process.env.IMAGE_MODE_URL;
assert.ok(url,'The isolated compiled image_mode example URL is required.');
await withTarget(async ({browser,send,evaluate,waitFor,exceptions}) => {
  console.log(`useImageMode lifecycle engine: ${browser.Browser}`);
  const id=name=>`document.getElementById('image-mode-${name}')`;
  const value=`${id('result')}?.dataset.mode`;
  const frames=()=>evaluate('new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)))');
  const click=name=>evaluate(`${id(name)}.click()`);
  const input=async (name,text)=>{
    await evaluate(`${id(name)}.focus();${id(name)}.select()`);
    await send('Input.insertText',{text});
  };
  const expectMode=async mode=>{
    await waitFor(`${value}===${JSON.stringify(mode)}`);
    assert.equal(await evaluate(`${id('pair')}.querySelector('[data-astryx-media]')?.dataset.astryxMedia??'none'`),mode);
  };
  const fallback=async goal=>{
    for(let step=0;step<3;step++){
      if(await evaluate(`${id('fallback')}.textContent===${JSON.stringify('Fallback: '+goal)}`))return;
      await click('fallback');
    }
    assert.equal(await evaluate(`${id('fallback')}.textContent`),'Fallback: '+goal);
  };
  await send('Network.enable');
  await send('Network.setBlockedURLs',{urls:['https://*']});
  await send('Page.addScriptToEvaluateOnNewDocument',{source:`(() => {
    window.imageProbeRequests=[];window.imageProbeBitmaps=[];
    const nativeFetch=window.fetch.bind(window),nativeBitmap=window.createImageBitmap;
    window.fetch=(src,options)=>{
      if(typeof src!=='string'||!src.startsWith('data:image/png;base64,'))return nativeFetch(src,options);
      return new Promise((resolve,reject)=>imageProbeRequests.push({src,signal:options.signal,mode:options.mode,
        release:()=>resolve(nativeFetch(src,{mode:'cors'})),
        fail:message=>reject(new TypeError(message)),
        http:()=>resolve(new Response('',{status:404})),
        decode:()=>resolve(new Response(new Blob(['not an image']))),
      }));
    };
    window.createImageBitmap=async (...args)=>{
      const bitmap=await nativeBitmap(...args),entry={closed:false},close=bitmap.close.bind(bitmap);
      imageProbeBitmaps.push(entry);bitmap.close=()=>{entry.closed=true;close();};return bitmap;
    };
  })()`});
  await send('Page.navigate',{url});
  await expectMode('none');
  const images=await evaluate(`(async()=>{
    async function png(paint){const c=new OffscreenCanvas(100,100);paint(c.getContext('2d'));const b=await c.convertToBlob();return 'data:image/png;base64,'+btoa(String.fromCharCode(...new Uint8Array(await b.arrayBuffer())));}
    const flat=color=>png(ctx=>{ctx.fillStyle=color;ctx.fillRect(0,0,100,100);});
    return {white:await flat('#fff'),black:await flat('#000'),red:await flat('#f00'),
      split:await png(ctx=>{ctx.fillStyle='#000';ctx.fillRect(0,0,100,100);ctx.fillStyle='#fff';ctx.fillRect(50,50,50,50);})};
  })()`);
  const count=()=>evaluate('imageProbeRequests.length');
  const request=async src=>{
    const before=await count();await input('source',src);
    await waitFor(`imageProbeRequests.length===${before+1}`);return before;
  };
  const finish=async (index,method='release',argument)=>{
    await evaluate(`imageProbeRequests[${index}].${method}(${argument===undefined?'':JSON.stringify(argument)})`);
    await waitFor(`imageProbeRequests[${index}].signal.aborted`);
  };
  // The fetch boundary is controlled; pixels and every hook result are real.
  for(const mode of ['none','dark','light']){
    const absentCount=await count();
    await fallback(mode);await expectMode(mode);
    assert.equal(await count(),absentCount,'absent sources preserve every fallback without fetching');
    for(const failure of ['CORS denied','Network connection lost','http','decode']){
      const index=await request(images.white);await expectMode(mode);
      if(failure==='http'||failure==='decode')await finish(index,failure);
      else await finish(index,'fail',failure);
      await expectMode(mode);
      await click('clear');await expectMode(mode);await frames();
      assert.equal(await count(),index+1,'clearing a source must not fetch');
    }
  }
  // All fallback alternatives update a pending request without re-fetching it.
  await fallback('none');const pending=await request(images.white);
  for(const mode of ['dark','light','none']){await fallback(mode);await expectMode(mode);}
  await frames();assert.equal(await count(),pending+1);
  await finish(pending);await expectMode('light');
  await fallback('dark');await expectMode('light');await frames();
  assert.equal(await count(),pending+1,'fallback-only changes preserve successful detection');

  await fallback('light');const split=await request(images.split);
  await expectMode('light');await finish(split);await expectMode('dark');
  await fallback('dark');await click('region');
  await waitFor(`imageProbeRequests.length===${split+2}`);
  await expectMode('dark');await finish(split+1);await expectMode('light');
  await click('region');await click('render');await frames();
  assert.equal(await count(),split+2,'equal inline region values and caller re-renders do not analyze again');
  assert.equal(await evaluate(`${id('result')}.dataset.tick`),'1');
  await fallback('light');const red=await request(images.red);
  await finish(red);await expectMode('dark');
  await fallback('dark');await input('threshold','0.4');
  await waitFor(`imageProbeRequests.length===${red+2}`);await finish(red+1);await expectMode('light');
  const beforeInvalid=await count();await input('threshold','NaN');
  await expectMode('dark');await frames();assert.equal(await count(),beforeInvalid,'invalid public settings use fallback without fetch');
  await fallback('light');await expectMode('light');await input('threshold','0.5');
  await waitFor(`imageProbeRequests.length===${beforeInvalid+1}`);await finish(beforeInvalid);await expectMode('dark');
  await click('invalid-region');await expectMode('light');await frames();
  assert.equal(await count(),beforeInvalid+1);
  await click('clear');await click('whole');await fallback('none');await expectMode('none');

  const old=await request(images.white);const replacement=await request(images.black);
  await waitFor(`imageProbeRequests[${old}].signal.aborted`);
  const bitmaps=await evaluate('imageProbeBitmaps.length');
  // Simulate a transport completing after cancellation. Actual decoding must
  // close the late bitmap without delivering it to the new Rust request.
  await evaluate(`imageProbeRequests[${old}].release()`);
  await waitFor(`imageProbeBitmaps.length===${bitmaps+1} && imageProbeBitmaps.at(-1).closed`);
  await expectMode('none');await finish(replacement);await expectMode('dark');
  const unmounted=await request(images.white);await click('mount');
  await waitFor(`${id('probe')}===null && imageProbeRequests[${unmounted}].signal.aborted`);
  const beforeLate=await evaluate('imageProbeBitmaps.length');
  await evaluate(`imageProbeRequests[${unmounted}].release()`);
  await waitFor(`imageProbeBitmaps.length===${beforeLate+1} && imageProbeBitmaps.at(-1).closed`);
  await click('mount');await expectMode('none');
  assert.equal(await count(),unmounted+1,'remount with absent source starts no analysis');

  // Missing canvas is a consumed error in the real compiled hook, not just a
  // default value observed before the asynchronous work had a chance to run.
  await fallback('light');await evaluate('window.savedOffscreenCanvas=OffscreenCanvas;window.OffscreenCanvas=undefined');
  const beforeUnsupported=await evaluate('imageProbeBitmaps.length');
  const unsupported=await request(images.black);await finish(unsupported);await expectMode('light');
  assert.equal(await evaluate('imageProbeBitmaps.length'),beforeUnsupported+1,'the unavailable-canvas case reached real bitmap decode');
  assert.equal(await evaluate('imageProbeBitmaps.at(-1).closed'),true,'the bitmap also closes when canvas construction fails');
  await evaluate('window.OffscreenCanvas=savedOffscreenCanvas');
  await click('clear');await expectMode('light');
  assert.equal(await evaluate('imageProbeRequests.every(entry=>entry.mode==="cors"&&entry.signal.aborted)'),true);
  assert.equal(await evaluate('imageProbeBitmaps.every(entry=>entry.closed)'),true);
  assert.equal(await evaluate('document.querySelector("canvas")===null'),true);
  assert.deepEqual(exceptions,[]);
  console.log('useImageMode compiled lifecycle: fallback matrix, live region/threshold, no-refetch values, errors, stale decode, cleanup/remount and missing canvas passed');
});
