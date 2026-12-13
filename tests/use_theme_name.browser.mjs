import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  // Set a host theme before the showcase mounts, independently of its providers.
  await send('Page.addScriptToEvaluateOnNewDocument', {source: `{
    const seed = () => document.documentElement.setAttribute('data-astryx-theme', 'harbor');
    if (document.documentElement) seed();
    else {
      const observer = new MutationObserver(() => {
        if (!document.documentElement) return;
        observer.disconnect();
        seed();
      });
      observer.observe(document, {childList: true});
    }
  }`});
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls:['https://*']});
  await send('Page.navigate', {url:process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8238'});

  const text = selector => `document.querySelector(${JSON.stringify(selector)})?.textContent`;
  const name = text('#theme-name-root');
  const scoped = text('#theme-name-value');
  const savedGlyph = async () => {
    const {label, hidden, glyph} = await evaluate(`(() => {
      const status = document.querySelector('#theme-name-saved');
      const icon = status.querySelector('.astryx-icon');
      return {
        label: status.textContent.trim(),
        hidden: icon.getAttribute('aria-hidden'),
        glyph: icon.querySelector('svg').innerHTML,
      };
    })()`);
    assert.equal(label, 'Saved');
    assert.equal(hidden, 'true');
    assert.ok(glyph);
    return glyph;
  };
  await waitFor(`${name} === 'harbor'`);
  assert.equal(await evaluate(scoped), 'harbor');
  const harborGlyph = await savedGlyph();

  // The literal name "default" is valid, but is not the absence case.
  await evaluate(`document.documentElement.setAttribute('data-astryx-theme', 'default')`);
  await waitFor(`${name} === 'default'`);
  assert.equal(await evaluate(scoped), 'harbor');
  const genericGlyph = await savedGlyph();
  assert.notEqual(genericGlyph, harborGlyph);

  await evaluate(`{
    const root = document.documentElement;
    root.setAttribute('data-theme', 'dark');
    root.removeAttribute('data-astryx-theme');
  }`);
  await waitFor(`${name} === 'No theme'`);
  assert.equal(await evaluate(scoped), 'harbor');
  assert.equal(await savedGlyph(), genericGlyph);

  await evaluate(`document.documentElement.setAttribute('data-astryx-theme', 'harbor')`);
  await waitFor(`${name} === 'harbor'`);
  assert.equal(await evaluate(scoped), 'harbor');
  assert.equal(await savedGlyph(), harborGlyph);
  assert.deepEqual(exceptions, []);
  console.log('useThemeName: root snapshot, live changes, absence, context precedence, and icon choice');
});
