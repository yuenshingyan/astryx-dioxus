import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

const url = process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8189';
const basic = '#dictation-live-basic';
const showcase = '#dictation-live-showcase';
const preview = '#dictation-meter-preview';
const dictation = '.astryx-chat-dictation-button';
const sendActions = '.astryx-chat-composer__send-actions';
const meter = `${dictation}__meter`;
const find = selector => `document.querySelector(${JSON.stringify(selector)})`;

async function open({send}, source) {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.addScriptToEvaluateOnNewDocument', {source});
  await send('Page.navigate', {url});
  await send('Page.bringToFront');
}

async function typeAndSend({send, evaluate, waitFor}, root) {
  const editor = find(`${root} textarea`);
  const sendButton = find(`${root} button[aria-label="Send"]`);
  await waitFor(editor);
  await evaluate(`${editor}.focus()`);
  await send('Input.insertText', {text: 'Typed without speech'});
  await waitFor(`${sendButton}?.getAttribute('aria-disabled') !== 'true' && ${editor}.value === 'Typed without speech'`);
  await evaluate(`${sendButton}.click()`);
  await waitFor(`${find(`${root} output`)}?.textContent === 'Messages sent: 1' && ${editor}.value === ''`);
}

await withTarget(async page => {
  const {send, evaluate, waitFor, exceptions} = page;
  await open(page, `window.SpeechRecognition = window.webkitSpeechRecognition = undefined;`);
  await waitFor(`${find(showcase)}?.textContent.includes('Speech recognition is not supported')`);
  await typeAndSend(page, basic);
  await typeAndSend(page, showcase);
  assert.equal(await evaluate(`${find(`${basic} ${dictation}, ${showcase} ${dictation}`)} === null`), true);

  const disabled = find('#dictation-unsupported button');
  assert.equal(await evaluate(`${disabled}.getAttribute('aria-disabled')`), 'true');
  assert.equal(await evaluate(`${disabled}.closest(${JSON.stringify(sendActions)}) === ${find(`${preview} ${sendActions}`)}`), true);
  await typeAndSend(page, preview);

  const button = find('#dictation-basic button');
  const bars = find(`#dictation-basic ${meter}`);
  const customName = 'Toggle microphone preview';
  assert.deepEqual(await evaluate(`[
    ${button}.getAttribute('aria-label'), ${button}.parentElement.dataset.size,
    ${button}.closest(${JSON.stringify(sendActions)}) === ${find(`${preview} ${sendActions}`)},
    !!${button}.querySelector('svg'),
  ]`), [customName, 'sm', true, true]);
  await evaluate(`${button}.focus()`);
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', text: '\r', windowsVirtualKeyCode: 13});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
  await waitFor(bars);
  assert.deepEqual(await evaluate(`[
    ${bars}.children.length, ${bars}.getAttribute('aria-hidden'), getComputedStyle(${bars}).height,
    getComputedStyle(${bars}).gap, getComputedStyle(${bars}.firstElementChild).width,
    ${button} === document.activeElement, !!${button}.querySelector('svg'),
    ${button}.getAttribute('aria-label'),
  ]`), [5, 'true', '14px', '1.5px', '2px', true, false, customName]);
  const clipping = await evaluate(`Number.parseFloat(${bars}.style.getPropertyValue('--_dictation-clip'))`);
  assert.ok(Math.abs(clipping - 50) < 0.00001, `Expected 50% within f32 rounding, got ${clipping}%`);
  await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'reduce'}]});
  await waitFor(`getComputedStyle(${bars}.firstElementChild).transitionDuration.split(',').every(s => s.trim() === '0s')`);
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'button' && node.name?.value === customName));
  await evaluate(`${button}.click()`);
  await waitFor(`!${bars} && !!${button}.querySelector('svg')`);
  assert.deepEqual(exceptions, []);
  console.log('ChatDictationButton: unsupported composers, small meter, name override, focus and reduced motion passed');
});

await withTarget(async page => {
  const {evaluate, waitFor, exceptions} = page;
  await page.send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-reduced-motion', value: 'no-preference'}]});
  // Replace external speech/audio services before mounting. No microphone or network service is used.
  await open(page, `
    window.dictationMock = {starts: 0, stops: 0, aborts: 0, releases: 0, sample: 'loud'};
    window.SpeechRecognition = undefined;
    window.webkitSpeechRecognition = class {
      start() {
        dictationMock.active = this;
        dictationMock.starts++;
        if (dictationMock.denyNext) {
          dictationMock.denyNext = false;
          this.onerror({error: 'not-allowed'});
        } else {
          this.onstart();
        }
      }
      stop() { dictationMock.stops++; }
      abort() { dictationMock.aborts++; }
      result(text, isFinal) {
        this.onresult({resultIndex: 0, results: [{0: {transcript: text}, isFinal}]});
      }
    };
    Object.defineProperty(navigator, 'mediaDevices', {value: {
      async getUserMedia() {
        return {getTracks: () => [{stop() { dictationMock.releases++; }}]};
      },
    }});
    window.AudioContext = class {
      state = 'suspended';
      async resume() {}
      async close() {}
      createMediaStreamSource() { return {connect() {}, disconnect() {}}; }
      createAnalyser() {
        let frames = 0;
        return {frequencyBinCount: 128, getByteFrequencyData(bins) {
          bins.fill(0);
          if (++frames > 30) {
            if (dictationMock.sample === 'quiet-low-band') bins.fill(10, 1, 3);
            else bins.fill(80, 3);
          }
        }};
      }
    };
  `);

  for (const [index, root] of [basic, showcase].entries()) {
    const wrapper = find(`${root} ${dictation}`);
    const button = find(`${root} ${dictation} button`);
    const bars = find(`${root} ${meter}`);
    const editor = find(`${root} textarea`);
    await waitFor(`${button}?.getAttribute('aria-label') === 'Start dictation'`);
    assert.deepEqual(await evaluate(`[
      ${wrapper}.dataset.size, ${wrapper}.parentElement === ${find(`${root} ${sendActions}`)},
      !!${button}.querySelector('svg'), dictationMock.starts,
    ]`), ['md', true, true, index]);
    await evaluate(`${button}.click()`);
    await waitFor(`${button}.getAttribute('aria-label') === 'Stop dictation'`);
    assert.equal(await evaluate('dictationMock.starts'), index + 1, 'activation starts recognition exactly once');
    await waitFor(`Number.parseFloat(${bars}?.style.getPropertyValue('--_dictation-clip')) > 0`);
    assert.deepEqual(await evaluate(`[
      ${bars}.childElementCount, getComputedStyle(${bars}).height, getComputedStyle(${bars}).gap,
      getComputedStyle(${bars}.firstElementChild).width, !!${button}.querySelector('svg'),
      Number.parseFloat(${bars}.children[1].style.getPropertyValue('--_dictation-scale')),
    ]`), [5, '18px', '2px', '2.5px', false, 1]);
    // Change samples at the external analyser boundary, not the component state.
    // This verifies the hook owns both frequency bands and volume across updates.
    assert.ok(await evaluate(`Math.abs(Number.parseFloat(${bars}.children[0].style.getPropertyValue('--_dictation-scale')) - 0.08) < 0.00001`));
    await evaluate(`dictationMock.sample = 'quiet-low-band'`);
    const quietScale = 0.08 + Math.sqrt((10 / 255) / 0.2) * 0.92;
    await waitFor(`Math.abs(Number.parseFloat(${bars}.children[0].style.getPropertyValue('--_dictation-scale')) - ${quietScale}) < 0.00001 &&
      Math.abs(Number.parseFloat(${bars}.children[1].style.getPropertyValue('--_dictation-scale')) - 0.08) < 0.00001 &&
      Number.parseFloat(${bars}.style.getPropertyValue('--_dictation-clip')) === 0`);
    assert.deepEqual(await evaluate(`[
      getComputedStyle(${bars}.firstElementChild).transitionProperty,
      getComputedStyle(${bars}.firstElementChild).transitionDuration,
    ]`), ['transform, background-color', '0.06s, 0.06s']);
    await evaluate(`dictationMock.sample = 'loud'`);
    await waitFor(`Number.parseFloat(${bars}.style.getPropertyValue('--_dictation-clip')) > 0`);
    if (root === showcase) {
      await evaluate(`dictationMock.active.onspeechstart()`);
      await waitFor(`${find(root)}.textContent.includes('Speaking detected') && ${find(`${root} meter`)}.value > 0`);
    }
    await evaluate(`dictationMock.active.result('working draft', false)`);
    await waitFor(`${find(root)}.textContent.includes('Interim: working draft')`);
    assert.equal(await evaluate(`${editor}.value`), '');
    await evaluate(`${button}.click()`);
    await waitFor(`dictationMock.stops === ${index + 1} && dictationMock.releases === ${index + 1}`);
    await evaluate(`dictationMock.active.result('dictated message', true); dictationMock.active.onend()`);
    await waitFor(`${editor}.value === 'dictated message' && ${button}.getAttribute('aria-label') === 'Start dictation'`);
    assert.equal(await evaluate(`!${bars} && !${find(root)}.textContent.includes('Interim:')`), true);
  }
  const button = find(`${showcase} ${dictation} button`);
  // The composer's buttons have their own nested status regions for loading.
  const status = find(`${showcase} > [role="status"]`);
  assert.equal(await evaluate(`${status} === null`), true);
  await evaluate(`dictationMock.denyNext = true; ${button}.click()`);
  await waitFor(`${status}?.textContent.includes('You can still type')`);
  assert.deepEqual(await evaluate(`[
    ${button}.getAttribute('aria-label'), !!${find(`${showcase} ${meter}`)},
    dictationMock.starts, dictationMock.aborts, dictationMock.releases,
  ]`), ['Start dictation', false, 3, 1, 2]);
  assert.deepEqual(exceptions, []);
  console.log('ChatDictationButton: both live templates, mocked microphone samples, transcripts, stop and error recovery passed');
});

await withTarget(async page => {
  const {send, evaluate, waitFor, exceptions} = page;
  // Exercise the standard constructor independently of the prefixed API above.
  // Missing AudioContext must not prevent speech from reaching a controlled draft.
  await open(page, `
    window.dictationMock = {starts: 0, stops: 0, instances: []};
    window.AudioContext = window.webkitAudioContext = undefined;
    window.webkitSpeechRecognition = class {
      constructor() { throw new Error('Standard SpeechRecognition must take precedence'); }
    };
    window.SpeechRecognition = class {
      constructor() { dictationMock.instances.push(this); }
      start() { dictationMock.active = this; dictationMock.starts++; this.onstart(); }
      stop() { dictationMock.stops++; }
      abort() { throw new Error('Graceful stop must not abort'); }
      result(resultIndex, segments) {
        this.onresult({resultIndex, results: segments.map(([transcript, isFinal]) =>
          ({0: {transcript}, isFinal}))});
      }
    };
  `);

  for (const [index, root] of [basic, showcase].entries()) {
    const button = find(`${root} ${dictation} button`);
    const editor = find(`${root} textarea`);
    const sendButton = find(`${root} button[aria-label="Send"]`);
    const interim = text => `${find(root)}.textContent.includes(${JSON.stringify(`Interim: ${text}`)})`;
    await waitFor(`${button}?.getAttribute('aria-label') === 'Start dictation'`);
    assert.deepEqual(await evaluate(`[dictationMock.starts, dictationMock.instances.length]`),
      [index, index], 'mounting and rendering never construct or start recognition');
    assert.equal(await evaluate(`${button}.closest(${JSON.stringify(sendActions)}) === ${find(`${root} ${sendActions}`)}`),
      true, 'live toggle is in composer sendActions');
    await evaluate(`${editor}.focus()`);
    await send('Input.insertText', {text: 'Typed prefix'});
    await waitFor(`${editor}.value === 'Typed prefix'`);
    await evaluate(`${button}.click()`);
    await waitFor(`${button}.getAttribute('aria-label') === 'Stop dictation'`);
    assert.deepEqual(await evaluate(`[
      dictationMock.starts, dictationMock.active.continuous,
      dictationMock.active.interimResults, typeof dictationMock.active.lang,
    ]`), [index + 1, true, true, 'string'], 'activation configures the standard recognizer');
    assert.ok(await evaluate(`dictationMock.active.lang.length > 0`), 'recognition has a locale');
    if (root === showcase) {
      await evaluate('dictationMock.active.onspeechstart()');
      await waitFor(`${find(root)}.textContent.includes('Speaking detected')`);
      await evaluate('dictationMock.active.onspeechend()');
      await waitFor(`${find(root)}.textContent.includes('Listening…') && !${find(root)}.textContent.includes('Speaking detected')`);
    }
    await evaluate(`dictationMock.active.result(0, [['first', false]])`);
    await waitFor(interim('first'));
    assert.equal(await evaluate(`${editor}.value`), 'Typed prefix', 'interim text does not overwrite the draft');
    await evaluate(`dictationMock.active.result(0, [[' first ', true], ['second', false]])`);
    await waitFor(`${editor}.value === 'Typed prefix first' && ${interim('second')}`);
    // Browser results are cumulative. Only results at/after resultIndex are new finals.
    await evaluate(`dictationMock.active.result(1, [[' first ', true], [' second ', true]])`);
    await waitFor(`${editor}.value === 'Typed prefix first second' && !${find(root)}.textContent.includes('Interim:')`);
    await evaluate(`${button}.click()`);
    await waitFor(`dictationMock.stops === ${index + 1}`);
    await evaluate(`dictationMock.active.result(2, [[' first ', true], [' second ', true], ['tail', true]]); dictationMock.active.onend()`);
    await waitFor(`${editor}.value === 'Typed prefix first second tail' && ${button}.getAttribute('aria-label') === 'Start dictation'`);
    assert.equal(await evaluate(`${find(`${root} ${meter}`)} === null`), true,
      'recognition end restores the idle control even without metering');
    await evaluate(`${sendButton}.click()`);
    await waitFor(`${find(`${root} output`)}?.textContent === 'Messages sent: 1' && ${editor}.value === ''`);
  }
  assert.deepEqual(exceptions, []);
  console.log('ChatDictationButton: standard recognition, typed draft append, cumulative finals and send passed');
});
