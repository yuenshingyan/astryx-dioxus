import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Behavior/geometry only: this suite does not establish pinned visual parity.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8128'});
  await waitFor(`document.querySelector('#layout-sidebar .astryx-layout-panel')`);
  await evaluate('document.fonts.ready');

  for (const dir of ['ltr', 'rtl']) {
    for (const id of ['dual', 'bleed', 'showcase', 'sidebar']) {
      const recipe = await evaluate(`(() => {
        const layout = document.getElementById('layout-${id}');
        const original = layout.getAttribute('dir');
        layout.dir = '${dir}';
        try {
          const header = layout.querySelector('.astryx-layout-header');
          const content = layout.querySelector('.astryx-layout-content');
          const footer = layout.querySelector('.astryx-layout-footer');
          const panels = [...layout.querySelectorAll('.astryx-layout-panel')];
          const rect = node => node.getBoundingClientRect();
          const text = node => node?.textContent.trim() ?? null;
          const round = n => Math.round(n * 1000) / 1000;
          const gaps = (a, b) => [round(rect(a).left - rect(b).left), round(rect(b).right - rect(a).right)];
          const rows = node => [...node.querySelectorAll('.astryx-list-item')].map(text);
          const buttons = footer ? [...footer.querySelectorAll('button')] : [];
          const table = content.querySelector('table');
          const section = content.querySelector('.astryx-section');
          const badge = header.querySelector('.astryx-badge');
          const inner = footer?.firstElementChild;
          const lastButton = buttons.at(-1);
          const actionEndGap = !lastButton ? null : '${dir}' === 'ltr'
            ? rect(inner).right - parseFloat(getComputedStyle(inner).paddingInlineEnd) - rect(lastButton).right
            : rect(lastButton).left - rect(inner).left - parseFloat(getComputedStyle(inner).paddingInlineEnd);
          return {
            title: text(header.querySelector('h4')),
            fill: layout.dataset.height,
            ancestry: [!!layout.closest('.astryx-card'), !!layout.closest('.astryx-section')],
            panels: panels.map(panel => ({
              side: panel.classList.contains('astryx-layout-panel--end') ? 'end' : 'start',
              width: round(rect(panel).width), rows: rows(panel),
              current: [...panel.querySelectorAll('[aria-current=true]')].map(text),
              text: text(panel), role: panel.getAttribute('role'),
              divider: getComputedStyle(panel).borderInlineEndWidth === '1px' || getComputedStyle(panel).borderInlineStartWidth === '1px',
              beside: panel.classList.contains('astryx-layout-panel--end')
                ? ('${dir}' === 'ltr' ? rect(panel).left === rect(content).right : rect(panel).right === rect(content).left)
                : ('${dir}' === 'ltr' ? rect(panel).right === rect(content).left : rect(panel).left === rect(content).right),
              row: [round(rect(panel).top - rect(content).top), round(rect(panel).bottom - rect(content).bottom)],
            })),
            headerGap: round(rect(content).top - rect(header).bottom),
            headerEdges: gaps(header, layout),
            footerGap: footer && round(rect(footer).top - rect(content).bottom),
            footerEdges: footer && gaps(footer, layout),
            dividers: [getComputedStyle(header).borderBlockEndWidth, footer && getComputedStyle(footer).borderBlockStartWidth],
            buttons: buttons.map(button => [text(button), button.classList.contains('astryx-button--primary')]),
            actionEndGap: actionEndGap === null ? null : round(actionEndGap),
            body: text(content), heading: text(content.querySelector('h5')),
            mutedCard: text(content.querySelector('.astryx-card')),
            cardVariant: content.querySelector('.astryx-card')?.getAttribute('data-variant') ?? null,
            badge: text(badge),
            badgeBesideHeading: badge && badge.parentElement === header.querySelector('h4').parentElement,
            padding: getComputedStyle(content).padding,
            table: table && {edges: gaps(table, content), name: table.getAttribute('aria-label'),
              headers: [...table.querySelectorAll('th')].map(text), cells: [...table.querySelectorAll('td')].map(text)},
            section: section && {edges: gaps(section, content), text: text(section)},
            order: [...layout.firstElementChild.children].map(node =>
              node.classList.contains('astryx-layout-header') ? 'header' :
              node.classList.contains('astryx-layout-footer') ? 'footer' : 'middle'),
          };
        } finally {
          if (original === null) layout.removeAttribute('dir'); else layout.setAttribute('dir', original);
        }
      })()`);
      const label = `${dir}: Layout${{dual: 'DualPanelLayout', bleed: 'FullBleedContent', showcase: 'Showcase', sidebar: 'SidebarLayout'}[id]}`;
      assert.equal(recipe.fill, 'fill', label);
      assert.equal(recipe.headerGap, 0, `${label}: content below header`);
      assert.deepEqual(recipe.headerEdges, [0, 0], `${label}: full-width header`);
      assert.equal(recipe.dividers[0], '1px', `${label}: header divider`);
      assert.deepEqual(recipe.order, id === 'dual' ? ['header', 'middle'] : ['header', 'middle', 'footer'], `${label}: slot order`);
      if (id !== 'dual') {
        assert.equal(recipe.footerGap, 0, `${label}: footer below content`);
        assert.deepEqual(recipe.footerEdges, [0, 0], `${label}: full-width footer`);
        assert.equal(recipe.dividers[1], '1px', `${label}: footer divider`);
        assert.equal(recipe.actionEndGap, 0, `${label}: actions at logical inline end`);
      }
      for (const panel of recipe.panels) {
        assert.equal(panel.divider, true, `${label}: divided ${panel.side} panel`);
        assert.equal(panel.beside, true, `${label}: logical ${panel.side} placement`);
        assert.deepEqual(panel.row, [0, 0], `${label}: equal panel/content row bounds`);
      }
      if (id === 'dual') {
        assert.equal(recipe.title, 'File Browser', label);
        assert.equal(recipe.ancestry[0], true, `${label}: Card composition`);
        assert.deepEqual(recipe.panels.map(p => [p.side, p.width]), [['start', 120], ['end', 120]], label);
        assert.deepEqual(recipe.panels[0].rows, ['Documents', 'Projects', 'Downloads'], `${label}: folders`);
        assert.deepEqual(recipe.panels[0].current, ['Projects'], `${label}: current folder`);
        assert.ok(recipe.panels[0].text.startsWith('Folders'), label);
        assert.equal(recipe.panels[1].text, 'DetailsSelect a file to view details', `${label}: details`);
        assert.ok(recipe.body.startsWith('Files'), `${label}: files lane`);
        assert.equal(recipe.mutedCard, 'Select a folder to view its contents', label);
        assert.equal(recipe.cardVariant, 'muted', `${label}: muted files Card`);
        assert.deepEqual(recipe.buttons, [], label);
      } else if (id === 'bleed') {
        assert.equal(recipe.title, 'Full Bleed Example', label);
        assert.equal(recipe.ancestry[0], true, label);
        assert.deepEqual(recipe.panels, [], label);
        assert.equal(recipe.padding, '0px', `${label}: explicit zero padding`);
        assert.deepEqual(recipe.table, {edges: [0, 0], name: 'Files', headers: ['Name', 'Size'], cells: ['report.pdf', '184 KB']}, `${label}: edge-to-edge table`);
        assert.deepEqual(recipe.section.edges, [0, 0], `${label}: edge-to-edge Section`);
        assert.equal(recipe.section.text, 'Section automatically escapes the parent container padding to fill edge-to-edge. Useful for wash backgrounds, tables, or images that need to span the full width.', label);
        assert.deepEqual(recipe.buttons, [['Close', false]], label);
      } else if (id === 'showcase') {
        assert.equal(recipe.title, 'Projects', label);
        assert.equal(recipe.ancestry[1], true, `${label}: Section composition`);
        assert.equal(recipe.badge, '3 active', label);
        assert.equal(recipe.badgeBesideHeading, true, `${label}: badge/title stack`);
        assert.deepEqual(recipe.panels.map(p => [p.side, p.width, p.rows, p.current]),
          [['start', 140, ['Dashboard', 'Analytics', 'Settings'], ['Dashboard']]], `${label}: list composition`);
        assert.equal(recipe.heading, 'Welcome back', label);
        assert.ok(recipe.body.includes('You have 3 active projects and 2 pending reviews.'), label);
        assert.deepEqual(recipe.buttons, [['New Project', true]], `${label}: button composition`);
      } else {
        assert.equal(recipe.title, 'Settings', label);
        assert.equal(recipe.ancestry[0], true, label);
        assert.deepEqual(recipe.panels.map(p => [p.side, p.width, p.role, p.rows, p.current]),
          [['start', 150, 'navigation', ['General', 'Account', 'Privacy', 'Notifications', 'Security'], ['General']]], `${label}: settings navigation`);
        assert.equal(recipe.heading, 'General Settings', label);
        assert.ok(recipe.body.includes('Configure your general preferences here. The sidebar navigation allows you to switch between different settings sections.'), label);
        assert.deepEqual(recipe.buttons, [['Reset', false], ['Save Changes', true]], `${label}: footer actions`);
      }
    }
  }
  assert.deepEqual(exceptions, []);
  console.log('Layout closure: Dual Panel, Full Bleed, Showcase and Sidebar behavior passed (not visual parity)');
});
