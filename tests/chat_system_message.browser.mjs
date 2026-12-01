import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8181'});
  await waitFor(`document.querySelectorAll('#chat-system-message-examples .astryx-chat-system-message').length === 20`);
  const measured = await evaluate(`(async () => {
    await document.fonts.ready;
    const section = document.querySelector('#chat-system-message-examples');
    const rows = [...section.querySelectorAll('.astryx-chat-system-message')];
    const rect = node => node.getBoundingClientRect();
    const center = box => (box.left + box.right) / 2;
    const near = (a, b) => Math.abs(a - b) <= 1;
    const dates = rows.filter(row => row.dataset.variant === 'divider');
    const defaults = rows.filter(row => row.dataset.variant === 'default');
    const source = defaults.find(row => row.querySelector('svg'));
    const reflow = ['ltr', 'rtl'].flatMap(direction => ['prose', 'rich'].map(kind => {
      // Probe the rendered component's layout without changing the named examples.
      const row = source.cloneNode(true);
      row.dir = direction;
      const content = row.firstElementChild;
      const body = row.querySelector('.astryx-chat-system-message__body');
      if (kind === 'rich') {
        const strong = document.createElement('strong');
        strong.textContent = 'ConversationReference'.repeat(2);
        body.replaceChildren('Updated ', strong, ' for everyone.');
      }
      source.parentElement.append(row);
      const icon = row.querySelector('svg');
      const wideHeight = rect(body).height;
      const wideIconWidth = rect(icon).width;
      const centeredWide = near(center(rect(row)), center(rect(content)));
      row.style.width = '125px';
      const result = {
        direction, kind, centeredWide,
        centeredNarrow: near(center(rect(row)), center(rect(content))),
        wraps: rect(body).height > wideHeight && row.scrollWidth <= row.clientWidth + 1,
        iconKeepsSize: wideIconWidth > 0 && near(rect(icon).width, wideIconWidth),
        iconLeads: direction === 'rtl' ? rect(icon).left >= rect(body).right - 1 :
          rect(icon).right <= rect(body).left + 1,
      };
      row.remove();
      return result;
    }));
    return {
      passive: rows.every(row => !row.matches('[role], [aria-live], [tabindex]') && !row.querySelector('[aria-live], [role="alert"], [role="status"], [role="log"]')),
      logOwnsRows: rows.every(row => row.closest('[role="log"]')?.getAttribute('aria-live') === 'polite'),
      defaults: defaults.length,
      defaultsHaveNoRules: defaults.every(row => !row.querySelector('[role="separator"], .astryx-divider__line')),
      dates: dates.length,
      labeledSideLines: dates.every(row => {
        const separator = row.querySelector('[role="separator"][aria-orientation="horizontal"]');
        const label = document.getElementById(separator?.getAttribute('aria-labelledby'));
        if (!label || label.parentElement !== separator || !label.textContent.trim()) return false;
        const [left, right] = separator.querySelectorAll(':scope > .astryx-divider__line');
        const hasPaint = line => line && rect(line).width > 0 && rect(line).height > 0 &&
          !['transparent', 'rgba(0, 0, 0, 0)'].includes(getComputedStyle(line).backgroundColor);
        return hasPaint(left) && hasPaint(right) && near(rect(left).right, rect(label).left) &&
          near(rect(right).left, rect(label).right);
      }),
      reflow,
    };
  })()`);
  const {reflow, ...transcript} = measured;
  assert.deepEqual(transcript, {
    passive: true, logOwnsRows: true, defaults: 13, defaultsHaveNoRules: true,
    dates: 7, labeledSideLines: true,
  });
  for (const {direction, kind, ...geometry} of reflow) {
    assert.deepEqual(geometry, {
      centeredWide: true, centeredNarrow: true, wraps: true, iconKeepsSize: true, iconLeads: true,
    }, direction + ' ' + kind);
  }
  const {nodes} = await send('Accessibility.getFullAXTree');
  assert.ok(nodes.some(node => !node.ignored && node.role?.value === 'separator' && node.name?.value === 'Today'));
  assert.deepEqual(exceptions, []);
  console.log('ChatSystemMessage: centered LTR/RTL reflow, named side-rule separators, and DOM log ownership passed');
});
