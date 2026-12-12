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
    ['MediaThemeShowcase', 'Media Overlay', 'dark', 'rgb(255, 255, 255)',
      [['Primary', 'primary'], ['Secondary', 'secondary'], ['Ghost', 'ghost']]],
    ['MediaThemeImageOverlay', 'Image Overlay', 'dark', 'rgb(255, 255, 255)',
      [['Watch', 'secondary'], ['Details', 'secondary']]],
    ['MediaThemeLightScrim', 'Light Scrim', 'light', 'rgb(17, 17, 17)', [['Open', 'ghost']]],
  ];
  for (const [id, title, scheme, foreground, actions] of examples) {
    assert.deepEqual(await evaluate(`(() => {
      const example = document.getElementById(${JSON.stringify(id)});
      const media = example.querySelector('.astryx-media-theme');
      const css = getComputedStyle(media);
      return [example.previousElementSibling.textContent, css.display, css.colorScheme, css.color,
        css.backgroundColor, css.backgroundImage, [...media.querySelectorAll('button')]
          .map(button => [button.textContent.trim(), button.dataset.variant])];
    })()`), [`MediaTheme — ${title}`, 'contents', scheme, foreground, 'rgba(0, 0, 0, 0)', 'none', actions], id);
  }

  assert.deepEqual(await evaluate(`(() => {
    // Section puts caller styles on its outer wrapper, not the inner padding box.
    const overlay = document.querySelector('#MediaThemeImageOverlay .astryx-media-theme').closest('.astryx-section-wrapper');
    const scrim = document.querySelector('#MediaThemeLightScrim .astryx-media-theme').closest('.astryx-section-wrapper');
    const gradient = getComputedStyle(overlay), light = getComputedStyle(scrim);
    return [gradient.backgroundImage.includes('linear-gradient('), gradient.position,
      light.backgroundColor, light.position, light.top, light.left,
      [...document.querySelectorAll('#MediaThemeImageOverlay img, #MediaThemeLightScrim img')]
        .map(img => [img.alt, img.naturalWidth > 0, getComputedStyle(img).objectFit])];
  })()`), [true, 'absolute', 'rgba(255, 255, 255, 0.82)', 'absolute', '16px', '16px',
    [['Landscape', true, 'cover'], ['Bright room', true, 'cover']]],
  'caller-owned gradient and light scrim retain loaded offline image backdrops');

  assert.deepEqual(await evaluate(`(() => {
    const overlay = document.getElementById('MediaThemeShowcase');
    const icon = overlay.querySelector('.astryx-icon');
    return [icon.getAttribute('aria-hidden'), getComputedStyle(icon).color, !!icon.querySelector('svg'),
      overlay.querySelector('.astryx-badge').textContent.trim(),
      getComputedStyle(overlay).backgroundImage.includes('url(')];
  })()`), ['true', 'rgb(255, 255, 255)', true, 'Live', true], 'Media Overlay content and backdrop');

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

  // Local media tokens remain local under either reader color preference.
  // These are inheritance assertions, not a pinned appearance comparison.
  const documentMode = await evaluate(`document.documentElement.getAttribute('data-theme')`);
  for (const preference of ['dark', 'light']) {
    await send('Emulation.setEmulatedMedia', {features: [{name: 'prefers-color-scheme', value: preference}]});
    for (const [id, , scheme, foreground, actions] of examples) {
      assert.deepEqual(await evaluate(`(() => {
        const media = document.getElementById(${JSON.stringify(id)}).querySelector('.astryx-media-theme');
        const css = getComputedStyle(media);
        const text = media.querySelector('.astryx-text');
        return [getComputedStyle(text).color,
          getComputedStyle(text).getPropertyValue('--color-text-primary') === css.getPropertyValue('--color-text-primary'),
          [...media.querySelectorAll('button')].map(button => [
            getComputedStyle(button).colorScheme,
            getComputedStyle(button).getPropertyValue('--color-text-primary') === css.getPropertyValue('--color-text-primary')
          ])];
      })()`), [foreground, true, actions.map(() => [scheme, true])],
      `${id}: child token inheritance with ${preference} reader preference`);
    }
    assert.deepEqual(await evaluate(`(() => {
      const ambient = document.getElementById('media-theme-ambient');
      const css = getComputedStyle(ambient);
      return [css.colorScheme, css.borderTopWidth, css.borderTopLeftRadius,
        ambient.closest('[data-astryx-theme]').dataset.astryxTheme,
        document.documentElement.getAttribute('data-theme')];
    })()`), ['light', '0px', '10px', 'media-docs', documentMode],
    'media overrides do not leak into the ambient sibling or change the app theme');
  }
  await send('Emulation.setEmulatedMedia', {features: []});
  await evaluate(`window.retainedWrapper = ${root}; window.retained = document.getElementById('media-theme-retained'); retained.value = 'Keep this'`);
  await next();
  await waitFor(`!${root}.hasAttribute('data-astryx-media')`);

  // On white, #959595 is just below 3:1 and #949494 is just above it.
  await evaluate(`${probe}.style.setProperty('--color-text-primary', '#959595')`);
  await waitFor(`${root}.dataset.astryxMedia === 'light'`);
  await evaluate(`${probe}.style.setProperty('--color-text-primary', '#949494')`);
  await waitFor(`!${root}.hasAttribute('data-astryx-media') && getComputedStyle(${root}).color === getComputedStyle(${probe}).color`);
  // Readability follows the theme's on-colors, not a hard-coded black/white side.
  await evaluate(`${probe}.style.setProperty('--color-text-primary', '#fff');
    ${probe}.style.setProperty('--color-on-dark', '#000');
    ${probe}.style.setProperty('--color-on-light', '#fff')`);
  await waitFor(`${root}.dataset.astryxMedia === 'dark'`);
  await evaluate(`${probe}.style.setProperty('--color-on-dark', '#fff');
    ${probe}.style.setProperty('--color-on-light', '#000')`);
  await waitFor(`${root}.dataset.astryxMedia === 'light'`);
  await evaluate(`${probe}.style.setProperty('--color-on-dark', '#000')`);
  await waitFor(`${root}.dataset.astryxMedia === 'dark'`); // Ties go to dark.
  await evaluate(`['--color-text-primary', '--color-on-dark', '--color-on-light']
    .forEach(token => ${probe}.style.removeProperty(token))`);

  await evaluate(`${probe}.style.backgroundImage = 'url(' + document.querySelector('#MediaThemeImageOverlay img').src + ')'`);
  await waitFor(`${root}.dataset.astryxMedia === 'dark'`); // Default fallback on image paint.
  await evaluate(`${probe}.style.backgroundImage = 'none'`);
  await waitFor(`!${root}.hasAttribute('data-astryx-media')`);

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
  assert.deepEqual(await evaluate(`(() => {
    const wrapper = ${root}, surface = ${probe};
    const css = getComputedStyle(wrapper), ambient = getComputedStyle(surface);
    return [css.color === ambient.color, css.colorScheme === ambient.colorScheme,
      css.getPropertyValue('--color-text-primary') === ambient.getPropertyValue('--color-text-primary'),
      css.backgroundColor, css.backgroundImage, getComputedStyle(surface).backgroundColor];
  })()`), [true, true, true, 'rgba(0, 0, 0, 0)', 'none', 'rgb(255, 255, 255)'],
  'Off restores ambient tokens/scheme without removing the caller-owned surface');
  assert.equal(await evaluate(`document.documentElement.getAttribute('data-theme')`), documentMode);
  assert.deepEqual(exceptions, []);
  console.log('MediaTheme: named examples, local overrides, automatic contrast and fallback, and retained DOM identity');
});
