import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8132'});
  const timer = `document.getElementById('timer-reactive')`;
  const elapsedSeconds = node => `Number(${node}.dateTime.slice(2, -1))`;
  await waitFor(`${timer} && ${elapsedSeconds(timer)} >= 3720`);
  await waitFor(`(() => {
    const heading = [...document.querySelectorAll('#timer-examples h4')]
      .find(node => node.textContent === 'Operation that started before mount');
    const reading = heading?.nextElementSibling?.querySelector('time');
    return reading && ${elapsedSeconds('reading')} >= 128;
  })()`);

  const examples = await evaluate(`(() => {
    const section = document.getElementById('timer-examples');
    const readings = (tag, title) => {
      const sample = [...section.querySelectorAll(tag)].find(node => node.textContent === title).nextElementSibling;
      return [...sample.querySelectorAll('time')];
    };
    const typography = time => {
      const {type, color, size} = time.parentElement.dataset;
      const weight = [...time.parentElement.classList].find(name => name.startsWith('astryx-text--weight-'));
      return [type, color, size ?? null, weight?.replace('astryx-text--weight-', '') ?? null];
    };
    const sample = title => readings('h4', title)[0];
    const pair = title => {
      const [elapsed, clock] = readings('h3', title);
      return [elapsed.textContent, clock.textContent, ${elapsedSeconds('clock')} - ${elapsedSeconds('elapsed')}];
    };
    const matchesCopy = time => {
      const copy = time.parentElement.parentElement;
      return ['color', 'fontSize', 'fontWeight', 'fontFamily', 'lineHeight']
        .every(prop => getComputedStyle(time)[prop] === getComputedStyle(copy)[prop])
        && getComputedStyle(time).display === 'inline'
        && getComputedStyle(time.parentElement).display === 'inline';
    };
    const [inline] = readings('h3', 'Timer — Inline');
    const copy = inline.parentElement.parentElement;
    const matching = sample('Match surrounding text');
    const typographyReadings = readings('h3', 'Timer — Typography');
    const [defaultStyle, emphasizedStyle] = typographyReadings.map(time => getComputedStyle(time));
    return {
      elapsed: [sample('Elapsed duration').textContent, typography(sample('Elapsed duration'))],
      stopwatch: sample('Stopwatch clock').textContent,
      previousStart: ${elapsedSeconds("sample('Operation that started before mount')")},
      match: [typography(matching), matchesCopy(matching),
        matching.parentElement.parentElement.textContent.startsWith('Processing for ')],
      prominent: typography(sample('Prominent elapsed time')),
      showcase: pair('Timer'),
      formats: pair('Timer — Formats'),
      pairTypography: ['Timer', 'Timer — Formats'].map(title => readings('h3', title).map(typography)),
      inline: [copy.textContent.startsWith('Processing for '), matchesCopy(inline), typography(inline)],
      inlineContext: [copy.dataset.type, copy.dataset.color,
        copy.textContent === 'Processing for ' + inline.textContent],
      typography: typographyReadings.map(typography),
      typographyContrast: [
        typographyReadings.map(time => time.parentElement.previousElementSibling.textContent),
        parseFloat(emphasizedStyle.fontSize) > parseFloat(defaultStyle.fontSize),
        Number(emphasizedStyle.fontWeight) > Number(defaultStyle.fontWeight),
        typographyReadings.every(time => /^\\d+m \\d{2}s$/.test(time.textContent)),
      ],
    };
  })()`);
  assert.match(examples.elapsed[0], /^\d+s$/);
  assert.deepEqual(examples.elapsed[1], ['supporting', 'secondary', null, null]);
  assert.match(examples.stopwatch, /^\d+:\d{2}$/);
  assert.ok(examples.previousStart >= 128);
  assert.deepEqual(examples.match, [['inherit', 'inherit', null, null], true, true]);
  assert.deepEqual(examples.prominent, ['body', 'primary', 'lg', 'semibold']);
  assert.deepEqual(examples.pairTypography, [
    [['body', 'primary', 'xl', 'semibold'], ['body', 'primary', 'xl', 'semibold']],
    [['body', 'primary', null, null], ['body', 'primary', null, null]],
  ]);
  for (const [elapsed, clock, secondsDifference] of [examples.showcase, examples.formats]) {
    assert.match(elapsed, /^1h \d{2}m$/);
    assert.match(clock, /^1:\d{2}:\d{2}$/);
    // If the pair is measured across a minute boundary, one may still show the previous reading.
    assert.ok(secondsDifference >= -1 && secondsDifference <= 60, String(secondsDifference));
  }
  assert.deepEqual(examples.inline, [true, true, ['inherit', 'inherit', null, null]]);
  assert.deepEqual(examples.inlineContext, ['body', 'primary', true]);
  assert.deepEqual(examples.typographyContrast, [['Default', 'Emphasized'], true, true, true]);
  assert.deepEqual(examples.typography, [
    ['supporting', 'secondary', null, null], ['body', 'primary', 'xl', 'semibold'],
  ]);
  assert.deepEqual(await evaluate(`(() => {
    window.ownedTime = ${timer};
    window.ownedText = ownedTime.firstChild;
    return [ownedTime.tagName, ${elapsedSeconds('ownedTime')} % 60, getComputedStyle(ownedTime).fontVariantNumeric,
      ownedTime.closest('[aria-live]') === null];
  })()`), ['TIME', 0, 'tabular-nums', true]);
  await evaluate(`document.getElementById('timer-toggle-format').click()`);
  await waitFor(`/^1:\\d{2}:\\d{2}$/.test(${timer}.textContent)`);
  const duration = await evaluate(`${timer}.dateTime`);
  await waitFor(`${timer}.dateTime !== '${duration}'`);

  const inlineSeconds = elapsedSeconds(`document.getElementById('timer-inline')`);
  await waitFor(`${inlineSeconds} >= 3`);
  await evaluate(`document.getElementById('timer-toggle-origin').click()`);
  await waitFor(`Math.abs(${elapsedSeconds(timer)} - ${inlineSeconds}) <= 1`);
  await evaluate(`document.getElementById('timer-toggle-origin').click()`);
  await waitFor(`${elapsedSeconds(timer)} >= 3753`);
  assert.equal(await evaluate(`${timer} === ownedTime && ownedTime.firstChild === ownedText`), true);
  await evaluate(`window.lastDuration = ownedTime.dateTime; document.getElementById('timer-toggle-mount').click()`);
  await waitFor(`${timer} === null`);
  const unmountedAt = await evaluate(inlineSeconds);
  await waitFor(`${inlineSeconds} >= ${unmountedAt + 2}`);
  assert.equal(await evaluate(`ownedTime.dateTime === lastDuration`), true);
  assert.deepEqual(exceptions, []);
  console.log('Timer: named examples, native duration, typography, format/origin changes, stable node identity, and unmount passed');
});
