// Separately named native Chrome/CDP cases derived from pinned 476a315
// Layer/__tests__/inputHold.interaction.browser.spec.ts. Added open-shadow
// regressions cover a Dioxus correction beyond that source pattern.
// No page network/build, gesture-host, pinned React, WebKit or hardware proof.
import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';
import {fixtureSource} from './input_hold.browser.mjs';

const source = await fixtureSource();
function mount(source) {
  const api=new Function(source)();
  document.head.innerHTML='<meta name="viewport" content="width=device-width, initial-scale=1">';
  document.body.innerHTML=`<style>
    body{margin:0;height:300vh}button{width:140px;height:60px}
    #under{position:fixed;bottom:10px;left:120px}
    dialog,#pop{padding:30px;border:0;margin:0;position:fixed;left:80px;top:180px;width:220px}
    #surface{position:absolute;left:80px;top:180px;width:220px;height:180px;background:white}
    #above{position:fixed;left:100px;top:200px;margin:0;padding:20px}
  </style><button id="under">Page</button>
  <dialog id="dialog"><button id="action">Action</button><p id="message">Message</p></dialog>
  <div id="pop" popover="auto"><button id="popAction">Popover action</button></div>
  <div id="surface" hidden><button id="surfaceAction">Surface action</button></div>
  <div id="above" popover="manual"><button id="aboveAction">Above action</button></div>`;
  const log={clicks:[],presses:[],ups:[],touches:[]}, stops=[];
  for(const type of ['pointermove','pointerdown','pointerup','pointercancel']) stops.push(api.subscribeInput(window,type,()=>{}));
  for(const id of ['action','popAction','surfaceAction','under','aboveAction']) document.getElementById(id).addEventListener('click',()=>log.clicks.push(id));
  const name=node=>api.isInputShield(node)?'shield':node?.id||node?.nodeName;
  document.addEventListener('pointerdown',event=>log.presses.push(`${event.pointerType}:${name(event.target)}`),true);
  document.addEventListener('pointerup',event=>log.ups.push(`${event.pointerType}:${name(event.target)}`),true);
  for(const type of ['touchstart','touchmove','touchend']) document.addEventListener(type,event=>log.touches.push(type),true);
  let release;
  window.fixture={api,log,
    open(id){const layer=document.getElementById(id);if(id==='dialog')layer.showModal();else if(id==='surface')layer.hidden=false;else layer.showPopover();},
    hold(id,scope='viewport'){release=api.holdInput(document.getElementById(id),{scope,until:new Promise(()=>{})});},
    release(){release?.();release?.();},
    point(id){const r=document.getElementById(id).getBoundingClientRect();return {x:r.x+r.width/2,y:r.y+r.height/2};},
    hit(point,past=false){const nodes=document.elementsFromPoint(point.x,point.y);return name(past?nodes.find(n=>!api.isInputShield(n)):nodes[0]);},
    clear(){for(const values of Object.values(log))values.length=0;},
    mountShadow(kind='ordinary'){
      const host=document.createElement('div');host.id='shadow-host';
      host.style.cssText='position:fixed;left:40px;top:140px;width:300px;height:420px';
      document.body.append(host);let root=host.attachShadow({mode:'open'});
      if(kind==='nested'){
        const inner=document.createElement('div');root.append(inner);root=inner.attachShadow({mode:'open'});
      }
      root.innerHTML='<style>button{width:140px;height:60px}#shadow-layer{position:relative;width:280px;height:220px;background:white}#shadow-beside{margin-top:30px}</style><div id="shadow-layer"><button id="shadow-action">Shadow action</button></div><button id="shadow-beside">Beside layer</button>';
      if(kind==='slotted'){
        const action=root.getElementById('shadow-action');action.replaceWith(document.createElement('slot'));host.append(action);
      }
      this.shadow=root;
      for(const id of ['shadow-action','shadow-beside']) this.shadowElement(id).addEventListener('click',()=>log.clicks.push(id));
      this.shadowEvents=[];
      document.addEventListener('touchstart',event=>this.shadowEvents.push({
        target:event.target.id,path:event.composedPath()[0]?.id,
        changed:Array.from(event.changedTouches,touch=>({target:touch.target.id,x:touch.clientX,y:touch.clientY})),
      }));
    },
    shadowElement(id){return this.shadow.getElementById(id)??document.getElementById(id);},
    shadowPoint(id){const r=this.shadowElement(id).getBoundingClientRect();return{x:r.x+r.width/2,y:r.y+r.height/2};},
    shadowHold(){release=api.holdInput(this.shadow.getElementById('shadow-layer'),{scope:'surface',until:new Promise(()=>{})});},
    stop(){release?.();stops.forEach(stop=>stop());},
  };
}
async function nativeCase(name, run) {
  await withTarget(async ctx => {
    const {send,evaluate,exceptions}=ctx;
    await send('Emulation.setDeviceMetricsOverride',{width:400,height:800,deviceScaleFactor:1,mobile:true});
    await send('Emulation.setTouchEmulationEnabled',{enabled:true,maxTouchPoints:5});
    await send('Page.navigate',{url:'about:blank'});
    await evaluate(`(${mount})(${JSON.stringify(source)})`);
    const act=expression=>evaluate(`fixture.${expression}`);
    const touch=async(type,points=[])=>send('Input.dispatchTouchEvent',{type,touchPoints:points.map((point,index)=>({...point,id:point.id??index+1,radiusX:1,radiusY:1,force:1}))});
    const tap=async point=>{await touch('touchStart',[point]);await touch('touchEnd');};
    const mouse=async(type,point,buttons=0,pointerType='mouse')=>send('Input.dispatchMouseEvent',{
      type,...point,button:type==='mouseMoved'?'none':'left',buttons,clickCount:type==='mouseMoved'?0:1,pointerType,
    });
    const click=async point=>{await mouse('mouseMoved',point);await mouse('mousePressed',point,1);await mouse('mouseReleased',point);};
    try {
      await run({...ctx,act,touch,tap,mouse,click});
      assert.deepEqual(exceptions,[],`${name}: page/listener errors`);
    } finally {await act('stop()');}
  });
  console.log(`input_hold_interaction: ${name} passed`);
}

await nativeCase('native modal viewport hit-testing, keyboard and release',async({act,tap,send,evaluate})=>{
  await act("open('dialog')");const point=await act("point('action')");
  await act("hold('dialog')");
  assert.equal(await act(`hit(${JSON.stringify(point)})`),'shield');
  assert.equal(await act('hit({x:12,y:12})'),'shield');
  assert.equal(await act(`hit(${JSON.stringify(point)},true)`),'action');
  await tap(point);assert.deepEqual(await act('log.clicks'),[]);
  await evaluate("document.getElementById('action').focus()");
  await send('Input.dispatchKeyEvent',{type:'keyDown',key:'Enter',code:'Enter',windowsVirtualKeyCode:13,text:'\r'});
  await send('Input.dispatchKeyEvent',{type:'keyUp',key:'Enter',code:'Enter',windowsVirtualKeyCode:13});
  assert.deepEqual(await act('log.clicks'),['action']);
  await act('release()');await tap(point);
  assert.deepEqual(await act('log.clicks'),['action','action']);
});

await nativeCase('native held drag past release and next free touch',async({act,touch,tap})=>{
  await act("open('pop')");const point=await act("point('popAction')");await act("hold('pop')");
  await touch('touchStart',[point]);
  await touch('touchMove',[{x:point.x,y:point.y+20}]);
  await act('release()');
  await touch('touchMove',[{x:point.x,y:point.y+40}]);await touch('touchEnd');
  assert.deepEqual(await act('log'),{clicks:[],presses:[],ups:[],touches:[]});
  await tap(point);assert.deepEqual(await act('log.clicks'),['popAction']);
});

await nativeCase('native stationary remembered mouse after touch and keyboard',async({act,tap,mouse,send})=>{
  await act("open('dialog')");const point=await act("point('action')"), message=await act("point('message')");
  await mouse('mouseMoved',point);await tap(message);
  await send('Input.dispatchKeyEvent',{type:'keyDown',key:'Shift',code:'ShiftLeft',windowsVirtualKeyCode:16});
  await send('Input.dispatchKeyEvent',{type:'keyUp',key:'Shift',code:'ShiftLeft',windowsVirtualKeyCode:16});
  await act('clear()');await act("hold('dialog')");
  assert.equal(await act(`hit(${JSON.stringify(point)})`),'action','known mouse hole after touch');
  await tap(point);assert.deepEqual(await act('log.clicks'),[]);
  await mouse('mousePressed',point,1);await mouse('mouseReleased',point);
  assert.deepEqual(await act('log.clicks'),['action']);
  assert.deepEqual(await act('log.ups'),['mouse:action']);
  await tap(point);assert.deepEqual(await act('log.clicks'),['action']);
});

await nativeCase('native mouse button-held shield stays raised until free motion',async({act,mouse})=>{
  await act("open('dialog')");const point=await act("point('action')");await act("hold('dialog')");
  // No earlier mouse move: hit-testing begins on the shield.
  await mouse('mousePressed',point,1);
  await mouse('mouseMoved',{x:point.x+5,y:point.y},1);
  assert.equal(await act(`hit(${JSON.stringify(point)})`),'shield');
  await mouse('mouseReleased',point);
  assert.deepEqual(await act('log.clicks'),[]);
  await mouse('mouseMoved',point);
  assert.equal(await act(`hit(${JSON.stringify(point)})`),'action');
});

await nativeCase('native light-dismiss touch held, mouse outside live',async({act,tap,click,evaluate})=>{
  await act("open('pop')");await act("hold('pop')");
  const outside={x:200,y:750};await tap(outside);
  assert.equal(await evaluate("document.getElementById('pop').matches(':popover-open')"),true);
  await click(outside);
  assert.equal(await evaluate("document.getElementById('pop').matches(':popover-open')"),false);
  assert.deepEqual(await act('log.clicks'),['under']);
});

await nativeCase('native earlier-down opening preserves outside light-dismiss',async({act,touch,evaluate})=>{
  await act("open('pop')");const point={x:20,y:780};
  await touch('touchStart',[point]);await act("hold('pop')");
  assert.notEqual(await act(`hit(${JSON.stringify(point)})`),'shield');
  await touch('touchEnd');
  assert.equal(await evaluate("document.getElementById('pop').matches(':popover-open')"),false);
});

await nativeCase('native surface page-live and pen-per-event capture',async({act,tap,mouse})=>{
  await act("open('surface')");await act("hold('surface','surface')");
  const surface=await act("point('surfaceAction')"), page=await act("point('under')");
  await tap(page);assert.deepEqual(await act('log.clicks'),['under']);
  await tap(surface);assert.deepEqual(await act('log.clicks'),['under']);
  await mouse('mouseMoved',surface); // lower shield, force trusted pen capture path
  await mouse('mousePressed',surface,1,'pen');await act('release()');
  await mouse('mouseReleased',surface,0,'pen');
  assert.deepEqual(await act('log.clicks'),['under']);
  await tap(surface);assert.deepEqual(await act('log.clicks'),['under','surfaceAction']);
});

for(const rootStyle of ['pointer-events:none','visibility:hidden']) {
  await nativeCase(`native inherited ${rootStyle} and later top-layer entry`,async({act,evaluate,tap})=>{
    await act("open('pop')");
    await evaluate(`document.getElementById('pop').style.cssText=${JSON.stringify(rootStyle)};document.getElementById('popAction').style.cssText='pointer-events:auto;visibility:visible'`);
    const point=await act("point('popAction')");await act("hold('pop')");
    assert.equal(await act(`hit(${JSON.stringify(point)})`),'shield');
    await tap(point);assert.deepEqual(await act('log.clicks'),[]);
    await act("open('above')");const upper=await act("point('aboveAction')");
    assert.equal(await act(`hit(${JSON.stringify(upper)})`),'aboveAction');
    assert.equal(await act(`hit(${JSON.stringify(upper)},true)`),'aboveAction');
  });
}

for(const kind of ['ordinary','nested','slotted']) {
await nativeCase(`native ${kind} open-shadow surface touch, keyboard, pen and outside input`,async({act,touch,tap,mouse,send,evaluate})=>{
  await act(`mountShadow(${JSON.stringify(kind)})`);
  const inside=await act("shadowPoint('shadow-action')"),outside=await act("shadowPoint('shadow-beside')");
  // Observe native changed-target grouping before the hold; do not infer a
  // Touch target from a retargeted Window event or from another changed touch.
  await touch('touchStart',[{...inside,id:1},{...outside,id:2}]);await touch('touchEnd');
  assert.deepEqual(await act('shadowEvents.map(event=>[event.path,event.changed.map(touch=>touch.target===event.target)])'),
    [['shadow-action',[true]],['shadow-beside',[true]]],'native changed touches retain their own dispatch groups');
  await act('clear()');await mouse('mouseMoved',inside);await act('shadowHold()');
  await tap(inside);
  assert.deepEqual(await act('log.presses'),[],'held shadow press must not reach Document Core listeners');
  assert.deepEqual(await act('log.clicks'),[],'held shadow touch must not activate content');
  await act('shadowEvents.splice(0)');
  await touch('touchStart',[{...inside,id:1},{...outside,id:2}]);
  assert.deepEqual(await act('shadowEvents.map(event=>event.path)'),['shadow-beside'],
    'simultaneous held/free touches in one host preserve the free dispatch target');
  await touch('touchEnd');await act('clear()');
  await evaluate("fixture.shadowElement('shadow-action').focus()");
  await send('Input.dispatchKeyEvent',{type:'keyDown',key:'Enter',code:'Enter',windowsVirtualKeyCode:13,text:'\r'});
  await send('Input.dispatchKeyEvent',{type:'keyUp',key:'Enter',code:'Enter',windowsVirtualKeyCode:13});
  assert.deepEqual(await act('log.clicks'),['shadow-action'],'keyboard remains live');
  await tap(outside);
  assert.deepEqual(await act('log.clicks'),['shadow-action','shadow-beside'],'outside sibling in the same host remains live');
  await act('clear()');await mouse('mouseMoved',inside);
  await mouse('mousePressed',inside,1,'pen');
  assert.deepEqual(await act('log.presses'),[],'trusted shadow pen is held before Core delivery');
  await act('release()');await mouse('mouseReleased',inside,0,'pen');
  assert.deepEqual(await act('log.clicks'),[],'held pen release cannot activate after hold release');
  await tap(inside);assert.deepEqual(await act('log.clicks'),['shadow-action']);
});
}

await nativeCase('native shadow surface pan scope and two-finger pinch',async({act,touch,mouse,evaluate,pause})=>{
  await act('mountShadow()');
  const inside={x:250,y:330},outside=await act("shadowPoint('shadow-beside')");
  const pan=async point=>{
    await touch('touchStart',[point]);
    for(let i=1;i<=8;i++){await touch('touchMove',[{x:point.x,y:point.y-i*20}]);await pause(16);}
    await pause(150);await touch('touchEnd');await pause(250);
  };
  await pan(inside);assert.ok(await evaluate('scrollY')>0,'unheld shadow baseline scrolls');
  await evaluate('scrollTo(0,0)');await pause(250);await act('clear()');
  await mouse('mouseMoved',inside);await act('shadowHold()');
  await pan(inside);assert.equal(await evaluate('scrollY'),0,'held shadow pan must not scroll');
  assert.deepEqual(await act('log.touches'),[],'held shadow Touch events do not reach Core');
  await pan(outside);assert.ok(await evaluate('scrollY')>0,'same-host outside pan stays live');
  await evaluate('scrollTo(0,0)');await pause(250);await act('clear()');
  await mouse('mouseMoved',inside);
  await touch('touchStart',[{id:1,x:130,y:300},{id:2,x:190,y:300}]);
  for(let i=1;i<=12;i++){
    await touch('touchMove',[{id:1,x:130-i*7,y:300},{id:2,x:190+i*7,y:300}]);await pause(16);
  }
  await touch('touchEnd');await pause(250);
  assert.ok(await evaluate('visualViewport.scale')>1.2,'held shadow pinch must actually zoom');
  assert.deepEqual(await act('log.touches'),[]);
});

await nativeCase('native one-finger pan blocked and two-finger pinch zoom preserved',async({act,touch,evaluate,pause})=>{
  const pan=async()=>{
    await touch('touchStart',[{x:200,y:600}]);
    for(let i=1;i<=12;i++){await touch('touchMove',[{x:200,y:600-i*25}]);await pause(16);}
    await pause(150);await touch('touchEnd');await pause(250);
  };
  await pan();assert.ok(await evaluate('scrollY')>0,'unheld baseline must scroll');
  await evaluate('scrollTo(0,0)');await pause(250);
  assert.equal(await evaluate('scrollY'),0);
  await act("open('pop')");await act("hold('pop')");await act('clear()');
  await pan();assert.equal(await evaluate('scrollY'),0,'held one-finger pan scrolls nothing');
  await touch('touchStart',[{id:1,x:170,y:400},{id:2,x:230,y:400}]);
  for(let i=1;i<=12;i++){
    await touch('touchMove',[{id:1,x:170-i*7,y:400},{id:2,x:230+i*7,y:400}]);await pause(16);
  }
  await touch('touchEnd');await pause(250);
  assert.ok(await evaluate('visualViewport.scale')>1.2,'native pinch must zoom, not just remain uncanceled');
  assert.deepEqual(await act('log.clicks'),[]);
  assert.deepEqual(await act('log.touches'),[]);
});
