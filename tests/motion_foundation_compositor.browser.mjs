import assert from 'node:assert/strict';
import {mkdirSync,writeFileSync} from 'node:fs';
import {withTarget} from './card_metrics.mjs';
import {decodePng} from './fixtures/use-press-feedback-closure/compare-png.mjs';
assert.ok(process.env.MOTION_FOUNDATION_URL);
// Independent critically damped analytic oracle, not the candidate solver.
const value=(seconds,response)=>300*(1-(1+2*Math.PI*seconds/response)*Math.exp(-2*Math.PI*seconds/response));
const triangular=elapsed=>{const phase=((elapsed%2000)+2000)%2000;return .6*(phase<=1000?phase:2000-phase);};
const firstPixel=(image,y,rgb)=>{
  for(let x=0;x<image.width;x++){const at=(y*image.width+x)*4;if(rgb.every((v,i)=>image.pixels[at+i]===v))return x;}
  return null;
};
function pageClock(frame,starts){
  const base=Math.floor((frame.t-starts[0])/2000)*2000;
  const candidates=[];
  for(const cycle of [base-2000,base,base+2000])for(const phase of [frame.c1/.6,2000-frame.c1/.6]){
    const time=starts[0]+cycle+phase;
    candidates.push({time,miss:Math.abs(triangular(time-starts[1])-frame.c2),stamp:Math.abs(time-frame.t)});
  }
  candidates.sort((a,b)=>a.miss-b.miss||a.stamp-b.stamp);
  assert.ok(candidates[0].miss<=2,JSON.stringify({frame,candidates}));
  return candidates[0].time;
}
function fit(frames,start,response){
  const offsets=frames.map(frame=>{
    let lo=0,hi=3;for(let i=0;i<60;i++){const mid=(lo+hi)/2;if(value(mid,response)<frame.x)lo=mid;else hi=mid;}
    return frame.at-start-lo*1000;
  }).sort((a,b)=>a-b);
  const median=offsets[Math.floor(offsets.length/2)];
  return {median,worst:Math.max(...frames.map(frame=>Math.abs(frame.x-value((frame.at-start-median)/1000,response))))};
}
// The standard isolated-target helper does not expose protocol events. A
// second owned CDP connection captures/acks frames while the first evaluates
// the deliberate busy task. Both connections address the SAME native target.
async function captureConnection(url){
  const socket=new WebSocket(url),pending=new Map(),events=new Map();let id=0;
  socket.onmessage=({data})=>{
    const message=JSON.parse(data),request=pending.get(message.id);
    if(request){pending.delete(message.id);clearTimeout(request.timer);message.error?request.reject(Error(JSON.stringify(message.error))):request.resolve(message.result);}
    if(message.method)events.get(message.method)?.(message.params);
  };
  await new Promise((resolve,reject)=>{socket.onopen=resolve;socket.onerror=reject;});
  const send=(method,params={})=>new Promise((resolve,reject)=>{
    const sequence=++id,timer=setTimeout(()=>{pending.delete(sequence);reject(Error('Capture CDP timeout '+method));},30000);
    pending.set(sequence,{resolve,reject,timer});socket.send(JSON.stringify({id:sequence,method,params}));
  });
  await send('Page.enable');
  return {send,events,close(){for(const request of pending.values())clearTimeout(request.timer);events.clear();socket.close();}};
}
await withTarget(async ({send,evaluate,waitFor,target,exceptions}) => {
  const capture=await captureConnection(target.webSocketDebuggerUrl);
  const events=capture.events;
  try {
  await send('Page.bringToFront');
  await send('Emulation.setDeviceMetricsOverride',{width:800,height:600,deviceScaleFactor:1,mobile:false});
  await send('Emulation.setTouchEmulationEnabled',{enabled:false});
  await send('Emulation.setEmulatedMedia',{features:[{name:'prefers-reduced-motion',value:'no-preference'}]});
  const reports=[];
  for(const kind of ['slow','fast','main-thread-negative']){
    await send('Page.navigate',{url:process.env.MOTION_FOUNDATION_URL});await waitFor('Boolean(window.__motionFoundation)');
    const starts=await evaluate(`(async()=>{
      const controls=[];
      for(const [top,color] of [[4,'#008000'],[16,'#ff00ff']]){
        const element=document.createElement('div');element.style.cssText='position:absolute;left:0;top:'+top+'px;width:8px;height:6px;background:'+color;
        document.body.append(element);const animation=element.animate([{translate:'0px'},{translate:'600px'},{translate:'0px'}],{duration:2000,iterations:Infinity,easing:'linear'});controls.push({element,animation});
      }
      await Promise.all(controls.map(c=>c.animation.ready));controls[1].animation.currentTime=500;
      await new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)));
      window.__motionControls=controls;return controls.map(c=>performance.timeOrigin+Number(c.animation.startTime));
    })()`);
    const shots=[],ackErrors=[];
    events.set('Page.screencastFrame',event=>{
      shots.push({t:event.metadata.timestamp*1000,data:event.data});
      void capture.send('Page.screencastFrameAck',{sessionId:event.sessionId}).catch(error=>ackErrors.push(error.message));
    });
    await capture.send('Page.startScreencast',{format:'png',maxWidth:800,maxHeight:600,everyNthFrame:1});
    let busy;
    try {
      busy=await evaluate(`(async()=>{
        const F=window.__motionFoundation,box=document.getElementById('motion-a');box.style.cssText='';
        let start;
        if(${JSON.stringify(kind)}==='main-thread-negative'){
          start=performance.now();const tick=time=>{box.style.translate=(300*Math.min(1,(time-start)/2000))+'px';window.__negativeFrame=requestAnimationFrame(tick);};window.__negativeFrame=requestAnimationFrame(tick);
        }else{
          const a=F.create(box);window.__busyEngine=a;
          const h=a.animate({x:300},{spring:{response:${kind==='fast'?'.25':'2'},dampingRatio:1}});start=await h.started;
        }
        return new Promise(resolve=>{
          const frame=time=>{
            if(time-start<40){requestAnimationFrame(frame);return;}
            setTimeout(()=>{const from=performance.now();while(performance.now()-from<1000){}resolve({from:performance.timeOrigin+from,to:performance.timeOrigin+performance.now(),start:performance.timeOrigin+start});},0);
          };requestAnimationFrame(frame);
        });
      })()`);
      // Deliberate capture tail after the fixed source1000ms block, not readiness.
      await new Promise(resolve=>setTimeout(resolve,200));
    } finally {
      await capture.send('Page.stopScreencast');events.delete('Page.screencastFrame');
      if(process.env.MOTION_EVIDENCE_DIR){
        const dir=process.env.MOTION_EVIDENCE_DIR+'/'+kind;mkdirSync(dir,{recursive:true});
        writeFileSync(dir+'/capture.json',JSON.stringify({busy,starts,ackErrors,frames:shots.map(({t})=>({t}))},null,2)+'\n');
        for(const [i,frame] of shots.entries())writeFileSync(dir+'/'+String(i).padStart(4,'0')+'.png',Buffer.from(frame.data,'base64'));
      }
      await evaluate('(()=>{if(window.__negativeFrame)cancelAnimationFrame(window.__negativeFrame);for(const c of window.__motionControls){c.animation.cancel();c.element.remove();}window.__motionFoundation.cleanup();return true;})()');
    }
    assert.deepEqual(ackErrors,[]);assert.ok(busy.to-busy.from>=1000);
    const decoded=shots.map(frame=>{
      const image=decodePng(Buffer.from(frame.data,'base64'));assert.equal(image.width,800);assert.equal(image.height,600);
      return {t:frame.t,x:firstPixel(image,60,[51,102,204]),c1:firstPixel(image,7,[0,128,0]),c2:firstPixel(image,19,[255,0,255])};
    }).filter(frame=>frame.x!==null&&frame.c1!==null&&frame.c2!==null).map(frame=>({...frame,at:pageClock(frame,starts)}));
    const inside=decoded.filter(frame=>frame.at>busy.from+20&&frame.at<busy.to-20);
    const quarters=[...new Set(inside.map(frame=>Math.floor((frame.at-busy.from)/((busy.to-busy.from)/4))))].sort();
    assert.deepEqual(quarters,[0,1,2,3],JSON.stringify({kind,busy,inside}));
    let judgement;
    if(kind==='fast'){
      const landed=inside.findIndex(frame=>frame.x>=299);
      assert.ok(landed>=0,'The spring must land INSIDE the busy window: '+JSON.stringify(inside));
      const after=decoded.filter(frame=>frame.at>=inside[landed].at);
      assert.ok(after.every(frame=>frame.x>=299),JSON.stringify(after));
      judgement={landedAt:inside[landed].at-busy.from,endHeld:true};
    }else{
      const actual=fit(inside,busy.start,2),faster=fit(inside,busy.start,1.8);
      if(kind==='slow'){
        assert.ok(actual.worst<=3,JSON.stringify({actual,inside}));assert.ok(faster.worst>6,JSON.stringify({actual,faster,inside}));assert.ok(Math.abs(actual.median)<20,JSON.stringify(actual));
      }else assert.ok(actual.worst>3,'The same analytic judgement must reject the main-thread mutant');
      judgement={actual,faster,uniqueX:new Set(inside.map(frame=>frame.x)).size};
    }
    const report={kind,busy,controls:starts,quarters,frames:decoded,judgement};reports.push(report);
    if(process.env.MOTION_EVIDENCE_DIR){
      const dir=process.env.MOTION_EVIDENCE_DIR+'/'+kind;mkdirSync(dir,{recursive:true});
      writeFileSync(dir+'/frames.json',JSON.stringify(report,null,2)+'\n');
    }
  }
  assert.deepEqual(exceptions,[]);
  console.log('Shared motion compositor: three native screencasts,1000ms busy windows, two independent compositor controls, all four quarters, source3px analytic/6px faster-clock discriminator, end-state hold and rejected main-thread mutant passed. '+JSON.stringify(reports.map(({kind,quarters,frames,judgement})=>({kind,quarters,frames:frames.length,judgement}))));
  } finally {capture.close();}
});
