import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8147'});
  const probe = `document.getElementById('media-theme-probe')`;
  const root = `${probe}.firstElementChild`;
  const next = () => evaluate(`document.getElementById('media-theme-cycle').click()`);
  await waitFor(`${probe}?.firstElementChild?.dataset.astryxMedia === 'dark' && [...document.querySelectorAll('#media-theme-examples img')].every(img => img.naturalWidth > 0)`);

  const examples = [
    ['MediaThemeShowcase', 'Media Overlay', 'dark', 'rgb(255, 255, 255)', ['Primary', 'Secondary', 'Ghost']],
    ['MediaThemeImageOverlay', 'Image Overlay', 'dark', 'rgb(255, 255, 255)', ['Watch', 'Details']],
    ['MediaThemeLightScrim', 'Light Scrim', 'light', 'rgb(17, 17, 17)', ['Open']],
  ];
  for (const [id, title, scheme, foreground, actions] of examples) {
    assert.deepEqual(await evaluate(`(() => {
      const example = document.getElementById(${JSON.stringify(id)});
      const media = example.querySelector('.astryx-media-theme');
      const css = getComputedStyle(media);
      return [example.previousElementSibling.textContent, css.display, css.colorScheme, css.color,
        css.backgroundColor, css.backgroundImage, [...media.querySelectorAll('button')].map(button => button.textContent.trim())];
    })()`), [`MediaTheme — ${title}`, 'contents', scheme, foreground, 'rgba(0, 0, 0, 0)', 'none', actions]);
  }

  assert.deepEqual(await evaluate(`(() => {
    const overlay = document.getElementById('MediaThemeShowcase');
    const icon = overlay.querySelector('.astryx-icon');
    return [icon.getAttribute('aria-hidden'), getComputedStyle(icon).color, !!icon.querySelector('svg'),
      overlay.querySelector('.astryx-badge').textContent.trim(),
      ...['primary', 'secondary', 'ghost'].map(variant => !!overlay.querySelector('.astryx-button--' + variant)),
      getComputedStyle(overlay).backgroundImage.includes('url(')];
  })()`), ['true', 'rgb(255, 255, 255)', true, 'Live', true, true, true, true]);
  assert.equal(await evaluate(`!!document.querySelector('#MediaThemeLightScrim .astryx-button--ghost')`), true);

  for (const [side, ambientScheme, ink, border] of [
    ['dark', 'light', 'rgb(219, 234, 254)', '1px'],
    ['light', 'dark', 'rgb(23, 37, 84)', '2px'],
  ]) {
    assert.deepEqual(await evaluate(`(() => {
      const surface = document.getElementById('media-theme-on-${side}');
      const text = surface.querySelector('.astryx-text');
      const button = surface.querySelector('button');
      const css = getComputedStyle(button);
      return [getComputedStyle(surface).colorScheme, css.colorScheme, getComputedStyle(text).color,
        css.color, css.borderTopWidth, css.borderTopLeftRadius];
    })()`), [ambientScheme, side, ink, ink, border, '10px']);
  }
  assert.deepEqual(await evaluate(`(() => {
    const css = getComputedStyle(document.getElementById('media-theme-ambient'));
    return [css.colorScheme, css.borderTopWidth, css.borderTopLeftRadius];
  })()`), ['light', '0px', '10px']);

  const documentMode = await evaluate(`document.documentElement.getAttribute('data-theme')`);
  await evaluate(`window.retainedWrapper = ${root}; window.retained = document.getElementById('media-theme-retained'); retained.value = 'Keep this'`);
  await next();
  await waitFor(`!${root}.hasAttribute('data-astryx-media')`);

  // On white, #959595 is just below 3:1 and #949494 is just above it.
  await evaluate(`${probe}.style.setProperty('--color-text-primary', '#959595')`);
  await waitFor(`${root}.dataset.astryxMedia === 'light'`);
  await evaluate(`${probe}.style.setProperty('--color-text-primary', '#949494')`);
  await waitFor(`!${root}.hasAttribute('data-astryx-media') && getComputedStyle(${root}).color === getComputedStyle(${probe}).color`);
  await evaluate(`${probe}.style.removeProperty('--color-text-primary')`);

  await next();
  await waitFor(`${root}.dataset.astryxMedia === 'light' && getComputedStyle(${probe}).backgroundImage.includes('linear-gradient')`);
  await evaluate(`${probe}.style.background = '#000'`);
  await waitFor(`${root}.dataset.astryxMedia === 'dark'`);
  await evaluate(`${probe}.style.backgroundImage = 'url(' + document.querySelector('#MediaThemeImageOverlay img').src + ')'`);
  await waitFor(`${root}.dataset.astryxMedia === 'light'`);

  await next();
  await waitFor(`${root}.dataset.astryxMediaMode === 'light' && ${root}.dataset.astryxMedia === 'light'`);
  await next();
  await waitFor(`${root}.dataset.astryxMediaMode === 'off' && !${root}.hasAttribute('data-astryx-media')`);
  assert.equal(await evaluate(`${root} === retainedWrapper && document.getElementById('media-theme-retained') === retained && retained.value === 'Keep this'`), true);
  assert.equal(await evaluate(`document.documentElement.getAttribute('data-theme')`), documentMode);
  assert.deepEqual(exceptions, []);
  console.log('MediaTheme: named examples, local overrides, automatic contrast and fallback, and retained DOM identity');
});
