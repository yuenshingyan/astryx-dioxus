import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';
assert.ok(process.env.RESIZABLE_SELECTION_URL);
await withTarget(async({send,evaluate,waitFor,exceptions})=>{
  await send('Page.bringToFront');await send('Emulation.setFocusEmulationEnabled',{enabled:true});
  await send('Page.addScriptToEvaluateOnNewDocument',{source:`
    window.__selectionMeasurements=[];
    const NativeResizeObserver=window.ResizeObserver;
    window.ResizeObserver=class extends NativeResizeObserver {
      constructor(callback) { super((entries,observer)=>{
        for (const entry of entries) window.__selectionMeasurements.push({id:entry.target.id,inline:entry.contentBoxSize?.[0]?.inlineSize});
        callback(entries,observer);
      }); }
    };
  `});
  await send('Page.navigate',{url:process.env.RESIZABLE_SELECTION_URL});
  const value=id=>`document.getElementById('${id}')?.textContent`;
  const expect=async(id,expected)=>waitFor(`${value(id)} === '${expected}'`);
  const click=async(id)=>evaluate(`document.getElementById('${id}').click();true`);
  const width=async(size)=>evaluate(`document.getElementById('selection-basis').style.width='${size}px';true`);
  await expect('selected-value',250);await expect('late-default-value',600);await expect('explicit-value',600);
  await evaluate(`window.__selectionKeys=[];document.addEventListener('keydown',event=>window.__selectionKeys.push({key:event.key,trusted:event.isTrusted}));document.querySelector('[aria-label="Selected region"]').focus();true`);
  await send('Input.dispatchKeyEvent',{type:'keyDown',key:'ArrowRight',code:'ArrowRight',windowsVirtualKeyCode:39});
  await send('Input.dispatchKeyEvent',{type:'keyUp',key:'ArrowRight',code:'ArrowRight',windowsVirtualKeyCode:39});
  await expect('selected-value',260);
  await width(0);await expect('selected-value',300);
  assert.equal(await evaluate('document.getElementById("selected-pane").getBoundingClientRect().width'),300);
  assert.equal(await evaluate(`document.querySelector('[aria-label="Selected region"]').getAttribute('aria-valuemin')`),'300');
  await width(600);await expect('selected-value',260);
  await width(400);await expect('selected-value',200);
  await width(0);await expect('selected-value',300);
  await width(600);await expect('selected-value',200);
  await evaluate('document.getElementById("selection-basis").remove();true');await expect('selected-value',300);
  await evaluate('const basis=document.createElement("div");basis.id="selection-basis";basis.style.cssText="width:500px;height:20px";document.body.append(basis);true');
  await expect('selected-value',200);
  await click('default-forty');await expect('late-default-value',480);
  await click('collapse-pending');await expect('late-default-value',0);
  await click('attach-default');
  await waitFor('document.getElementById("late-default-basis")?.getBoundingClientRect().width === 333');
  await waitFor('window.__selectionMeasurements.some(entry=>entry.id === "late-default-basis" && entry.inline === 333)');
  assert.equal(await evaluate(value('late-default-value')),'0');
  await evaluate('new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)))');
  await click('expand-pending');await expect('late-default-value',133);
  await click('default-eighty');
  await evaluate('new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)))');
  assert.equal(await evaluate(value('late-default-value')),'133');
  await evaluate('document.getElementById("late-default-basis").style.width="500px";true');
  await evaluate('new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)))');
  assert.equal(await evaluate(value('late-default-value')),'133');
  await click('choose-before-measurement');await expect('explicit-value',93);
  await click('attach-user');
  await waitFor('window.__selectionMeasurements.some(entry=>entry.id === "late-user-basis" && entry.inline === 333)');
  await evaluate('new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)))');
  assert.equal(await evaluate(value('explicit-value')),'93');
  assert.deepEqual(await evaluate('window.__selectionKeys'),[{key:'ArrowRight',trusted:true}]);
  assert.deepEqual(exceptions,[]);
  console.log('Resizable selection: trusted selected pixels survive temporary min/max projection, zero/lost/replaced basis and real clamps; pending collapsed/default and explicit choices resolve once against actual native bases.');
});
