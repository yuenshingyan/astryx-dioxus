import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

// Contract/geometry checks only. This suite is not a pinned raster comparison.
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Network.enable');
  await send('Network.setBlockedURLs', {urls: ['https://*']});
  await send('Page.navigate', {url: process.env.SHOWCASE_URL ?? 'http://127.0.0.1:8329'});
  const controls = "[...document.querySelectorAll('#selector-examples .astryx-rich-selector__trigger')]";
  await waitFor(`${controls}.length >= 12`);
  await evaluate('document.fonts.ready');
  const named = name => `${controls}.find(button => document.getElementById(button.getAttribute('aria-labelledby'))?.textContent === ${JSON.stringify(name)})`;
  const calendar = named('Calendar view');
  const density = named('Density');
  const department = named('Department');
  assert.deepEqual(await evaluate(`${controls}.map(button => button.parentElement.dataset.size).filter(size => size !== 'md')`), []);
  assert.equal(await evaluate(`getComputedStyle(${calendar}).backgroundColor`), 'rgba(0, 0, 0, 0)');
  assert.equal(await evaluate(`${calendar}.parentElement.dataset.variant`), 'ghost');
  assert.equal(await evaluate(`${department}.parentElement.dataset.variant`), 'input');
  assert.equal(await evaluate(`getComputedStyle(${department}).borderTopStyle`), 'solid');
  assert.ok(await evaluate(`parseFloat(getComputedStyle(${department}).borderTopWidth) > 0`));
  assert.ok(await evaluate(`Math.abs(${department}.getBoundingClientRect().height - parseFloat(getComputedStyle(${department}.parentElement).getPropertyValue('--size-element-md'))) < 1`));

  const statuses = await evaluate(`${controls}.filter(button => button.parentElement.dataset.status).map(button => ({
    severity: button.parentElement.dataset.status,
    invalid: button.getAttribute('aria-invalid'),
    descriptions: (button.getAttribute('aria-describedby') ?? '').split(/\\s+/).filter(Boolean).map(id => {
      const node = document.getElementById(id);
      return node ? {text: node.textContent, role: node.getAttribute('role'), placement: node.dataset.variant ?? null} : null;
    }),
  }))`);
  assert.equal(statuses.length, 4);
  assert.ok(statuses.every(status => status.descriptions.every(Boolean)), 'all description references resolve');
  assert.deepEqual(statuses.map(status => status.severity), ['warning', 'error', 'warning', 'success']);
  assert.deepEqual(statuses.map(status => status.invalid), [null, 'true', null, null]);
  assert.equal(statuses[0].descriptions[0].role, 'tooltip');
  assert.equal(statuses[0].descriptions[0].text, 'This setting affects all users');
  assert.equal(statuses[1].descriptions[0].placement, 'attached');
  assert.equal(statuses[1].descriptions[0].text, 'Please select a role');
  assert.equal(statuses[2].descriptions[0].placement, 'attached');
  assert.equal(statuses[2].descriptions[0].text, 'Viewer has limited access');
  assert.deepEqual(statuses[3].descriptions, [], 'message-free success has no dangling description');
  assert.ok(await evaluate(`!${density}.querySelector('.astryx-rich-selector__chevron')`));

  await evaluate(`${calendar}.click()`);
  await waitFor(`${calendar}.getAttribute('aria-expanded') === 'true'`);
  const rows = `${calendar}.parentElement.querySelectorAll('[role=option]')`;
  const geometry = await evaluate(`[...${rows}].map(row => {
    const content = row.querySelector('.astryx-rich-selector__row-content');
    const children = [...row.children];
    const selected = row.getAttribute('aria-selected') === 'true';
    const bounds = row.getBoundingClientRect();
    const value = content.getBoundingClientRect();
    return {selected, children: children.length, contentFirst: children[0] === content,
      width: value.width, available: bounds.width - parseFloat(getComputedStyle(row).paddingLeft) - parseFloat(getComputedStyle(row).paddingRight),
      markWidth: selected ? children.at(-1).getBoundingClientRect().width : 0};
  })`);
  assert.equal(geometry.length, 3);
  assert.equal(geometry.filter(row => row.selected).length, 1);
  for (const row of geometry) {
    assert.ok(row.contentFirst, 'default indicator is at the logical end');
    if (row.selected) {
      assert.equal(row.children, 2);
      assert.ok(row.markWidth > 0, 'selected mark occupies space');
      assert.ok(row.width < row.available, 'selected content leaves room for the end mark');
    } else {
      assert.equal(row.children, 1, 'empty indicator creates no layout child');
      assert.ok(Math.abs(row.width - row.available) < 1, 'unselected content takes the full inner row width with no reserved mark/gap');
    }
  }
  await evaluate(`${calendar}.click()`);

  const root = "document.querySelector('#selector-contract-fixtures .astryx-rich-selector')";
  const button = `${root}.querySelector('.astryx-rich-selector__trigger')`;
  const toggle = id => evaluate(`document.getElementById('selector-contract-${id}').click()`);
  const data = () => evaluate("Array.from(new FormData(document.getElementById('selector-contract-form')))");
  const request = "document.getElementById('selector-contract-request').textContent";
  const clear = `${root}.querySelector('.astryx-rich-selector__clear button')`;
  await waitFor(button);
  assert.deepEqual(await data(), [['contract-role', 'Editor']]);

  // The caller can reject either a selected value or null; no uncontrolled fallback.
  await toggle('reject');
  await evaluate(`${button}.click()`);
  await waitFor(`${root}.dataset.open === 'true'`);
  await evaluate(`${root}.querySelectorAll('[role=option]')[1].click()`);
  await waitFor(`${request} === 'Viewer' && ${root}.dataset.open === 'false'`);
  assert.deepEqual(await data(), [['contract-role', 'Editor']]);
  await evaluate(`${clear}.click()`);
  await waitFor(`${request} === 'null'`);
  assert.deepEqual(await data(), [['contract-role', 'Editor']]);
  await toggle('reject');
  await evaluate(`${clear}.click()`);
  await waitFor(`${root}.querySelector('input[type=hidden]').value === ''`);
  assert.deepEqual(await data(), [['contract-role', '']]);
  assert.equal(await evaluate(`${clear} === null`), true);
  await evaluate(`${button}.click()`);
  await waitFor(`${root}.dataset.open === 'true'`);
  await evaluate(`${root}.querySelectorAll('[role=option]')[1].click()`);
  await waitFor(`${root}.querySelector('input[type=hidden]').value === 'Viewer'`);
  assert.deepEqual(await data(), [['contract-role', 'Viewer']]);

  await toggle('readonly');
  await waitFor(`${button}.getAttribute('aria-readonly') === 'true'`);
  assert.equal(await evaluate(`${button}.getAttribute('role')`), 'combobox');
  assert.equal(await evaluate(`${root}.querySelector('[role=listbox], .astryx-rich-selector__clear, .astryx-rich-selector__chevron')`), null);
  assert.equal(await evaluate(`getComputedStyle(${button}).opacity`), '1');
  assert.equal(await evaluate(`getComputedStyle(${button}.querySelector('.astryx-rich-selector__value')).opacity`), '1');
  await evaluate(`${button}.focus(); ${button}.click()`);
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13});
  assert.ok(await evaluate(`document.activeElement === ${button} && ${root}.dataset.open === 'false'`));
  assert.deepEqual(await data(), [['contract-role', 'Viewer']]);

  await toggle('disabled');
  await waitFor(`${button}.getAttribute('aria-disabled') === 'true'`);
  assert.equal(await evaluate(`${button}.hasAttribute('aria-readonly') || ${button}.disabled`), false);
  await evaluate(`${button}.focus(); ${button}.click()`);
  for (const key of ['Enter', ' ', 'ArrowDown']) {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key});
  }
  assert.ok(await evaluate(`document.activeElement === ${button} && ${root}.dataset.open === 'false'`));
  assert.deepEqual(await data(), []);
  const tooltip = `document.getElementById(${button}.getAttribute('aria-describedby'))`;
  await waitFor(`${tooltip}?.matches(':popover-open')`);
  assert.equal(await evaluate(`${tooltip}.textContent`), 'Permission required');
  await evaluate(`${button}.blur()`);
  await waitFor(`!${tooltip}.matches(':popover-open')`);
  const bounds = await evaluate(`(() => { ${button}.scrollIntoView({block:'center'}); const r = ${button}.getBoundingClientRect(); return {x:r.x+r.width/2,y:r.y+r.height/2}; })()`);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', ...bounds});
  await waitFor(`${tooltip}.matches(':popover-open')`);
  await send('Input.dispatchMouseEvent', {type: 'mouseMoved', x: 0, y: 0});
  await toggle('disabled');
  await toggle('readonly');

  const team = named('Team');
  await evaluate(`${team}.click()`);
  await waitFor(`${team}.parentElement.querySelector('dialog[open] [role=listbox]')`);
  await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27});
  await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27});
  await waitFor(`${team}.getAttribute('aria-expanded') === 'false'`);

  // Exercise the real matchMedia subscription, not a mocked DOM attribute.
  try {
    for (const [width, touch, sheet] of [[1000, false, false], [390, false, false], [1000, true, false], [390, true, true]]) {
      await send('Emulation.setDeviceMetricsOverride', {width, height: 800, deviceScaleFactor: 1, mobile: touch});
      await send('Emulation.setTouchEmulationEnabled', {enabled: touch});
      await waitFor(`matchMedia('(max-width: 639px) and (pointer: coarse)').matches === ${sheet} && ${root}.dataset.sheet === '${sheet}'`);
      await evaluate(`${button}.click()`);
      await waitFor(`${root}.dataset.open === 'true'`);
      if (sheet) {
        await waitFor(`${root}.querySelector('dialog[open] [role=listbox]')`);
      } else {
        await waitFor(`${root}.querySelector('[popover]:popover-open [role=listbox]')`);
      }
      // A second trigger click is not available behind a modal sheet; Escape closes both.
      await send('Input.dispatchKeyEvent', {type: 'keyDown', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27});
      await send('Input.dispatchKeyEvent', {type: 'keyUp', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27});
      await waitFor(`${root}.dataset.open === 'false'`);
    }
  } finally {
    await send('Emulation.setTouchEmulationEnabled', {enabled: false});
    await send('Emulation.clearDeviceMetricsOverride');
  }
  const contentRoot = id => `document.querySelector('#selector-${id} .astryx-rich-selector')`;
  const mixed = contentRoot('mixed-content');
  const mixedButton = `${mixed}.querySelector('.astryx-rich-selector__trigger')`;
  const mixedRows = `${mixed}.querySelectorAll('[role=option]')`;
  const key = async (key, code) => {
    await send('Input.dispatchKeyEvent', {type: 'keyDown', key, code: key, windowsVirtualKeyCode: code});
    await send('Input.dispatchKeyEvent', {type: 'keyUp', key, code: key, windowsVirtualKeyCode: code});
  };
  await evaluate(`${mixedButton}.scrollIntoView({block:'center'}); ${mixedButton}.focus()`);
  await waitFor(`getComputedStyle(${mixedButton}.querySelector('.astryx-rich-selector__chevron')).rotate === 'none' || getComputedStyle(${mixedButton}.querySelector('.astryx-rich-selector__chevron')).rotate === '0deg'`);
  await key('ArrowDown', 40);
  await waitFor(`${mixed}.dataset.open === 'true'`);
  assert.deepEqual(await evaluate(`[...${mixedRows}].map(row => [
    row.querySelector('.astryx-item__label').textContent,
    row.getAttribute('aria-selected'), row.getAttribute('aria-disabled'),
    row.dataset.highlighted ?? null,
    row.querySelector('.astryx-item__description')?.textContent ?? null,
    row.querySelector('.astryx-item__start')?.textContent ?? null,
  ])`), [
    ['Plain', 'false', null, null, null, null],
    ['Editor', 'true', null, 'true', 'Can publish', '★'],
    ['Admin', 'false', 'true', null, null, null],
  ]);
  assert.equal(await evaluate(`${mixed}.querySelectorAll('[role=separator]').length`), 1);
  assert.equal(await evaluate(`${mixed}.querySelector('[role=group]').getAttribute('aria-label')`), 'Team');
  await waitFor(`getComputedStyle(${mixedButton}.querySelector('.astryx-rich-selector__chevron')).rotate === '180deg'`);
  await key('ArrowUp', 38);
  await waitFor(`${mixedRows}[0].dataset.highlighted === 'true'`);
  assert.equal(await evaluate(`${mixedRows}[1].getAttribute('aria-selected')`), 'true', 'highlight is independent of selection');
  await evaluate(`${mixedRows}[2].click()`);
  assert.equal(await evaluate(`${mixed}.dataset.open`), 'true', 'disabled row does not commit or close');
  assert.equal(await evaluate(`${mixedButton}.querySelector('.astryx-item__label').textContent`), 'Editor');
  await key('Escape', 27);

  // Assert actual live-region DOM writes, not speech or guessed ReactNode text.
  await evaluate(`(() => {
    window.__selectorEmptyAnnouncements = [];
    window.__selectorEmptyObserver = new MutationObserver(records => {
      const region = document.querySelector('[data-astryx-live-region=polite]');
      if (region?.textContent && records.some(record => region.contains(record.target)
        || [...record.addedNodes].includes(region))) {
        window.__selectorEmptyAnnouncements.push(region.textContent);
      }
    });
    window.__selectorEmptyObserver.observe(document.body, {subtree:true,childList:true,characterData:true});
  })()`);
  const empty = contentRoot('empty-content');
  const emptyButton = `${empty}.querySelector('.astryx-rich-selector__trigger')`;
  const search = `${empty}.querySelector('input[role=combobox]')`;
  const emptyNode = `${empty}.querySelector('.astryx-rich-selector__empty')`;
  const openEmpty = async () => {
    await evaluate(`${emptyButton}.click()`);
    await waitFor(`${empty}.dataset.open === 'true' && document.activeElement === ${search}`);
  };
  const searchFor = async value => {
    await evaluate(`(() => { const input = ${search}; input.value = ${JSON.stringify(value)}; input.dispatchEvent(new Event('input', {bubbles:true})); })()`);
  };
  const announced = text => waitFor(`window.__selectorEmptyAnnouncements.includes(${JSON.stringify(text)})`);
  try {
    assert.equal(await evaluate(`${emptyButton}.querySelector('.astryx-rich-selector__placeholder').textContent`), 'Select...');
    await openEmpty();
    assert.equal(await evaluate(`${search}.placeholder`), 'Search...');
    assert.equal(await evaluate(`${emptyNode}.textContent`), 'No options');
    await announced('No options');
    await searchFor('missing');
    await waitFor(`${emptyNode}.textContent === 'No results found'`);
    await announced('No results found');
    await key('Escape', 27);
    await waitFor(`${empty}.dataset.open === 'false'`);
    await evaluate("document.getElementById('selector-empty-custom').click()");
    await openEmpty();
    await announced('No projects');
    assert.equal(await evaluate(`${emptyNode}.textContent`), 'No projectsHidden empty decoration');
    await searchFor('missing');
    await waitFor(`${emptyNode}.querySelector('em')?.textContent === 'projects'`);
    await announced('No matching projects');
    assert.ok(await evaluate(`window.__selectorEmptyAnnouncements.every(text => !text.includes('Hidden'))`), 'aria-hidden decoration is omitted from live-region text');
    await key('Escape', 27);
    await waitFor(`${empty}.dataset.open === 'false'`);
    await evaluate("document.getElementById('selector-empty-loading').click()");
    await waitFor(`${emptyButton}.getAttribute('aria-busy') === 'true'`);
    await evaluate('window.__selectorEmptyAnnouncements = []');
    await openEmpty();
    await searchFor('missing');
    await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
    assert.equal(await evaluate(emptyNode), null, 'loading suppresses empty search content');
    await searchFor('');
    await evaluate('new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))');
    assert.equal(await evaluate(emptyNode), null, 'loading suppresses empty list content');
    assert.deepEqual(await evaluate('window.__selectorEmptyAnnouncements'), [], 'loading has no empty-state live-region writes');
    await key('Escape', 27);
    await waitFor(`${empty}.dataset.open === 'false'`);
  } finally {
    await evaluate('window.__selectorEmptyObserver.disconnect(); delete window.__selectorEmptyObserver');
  }

  const tall = await evaluate(`['standalone','grouped'].map(kind => {
    const trigger = document.querySelector('#selector-tall-' + kind + ' .astryx-rich-selector__trigger');
    const value = trigger.querySelector('.astryx-rich-selector__value');
    const group = trigger.closest('.astryx-input-group');
    return {triggerHeight:trigger.getBoundingClientRect().height,
      valueHeight:value.getBoundingClientRect().height, childHeight:value.firstElementChild.getBoundingClientRect().height,
      overflow:getComputedStyle(value).overflowY, groupHeight:group?.getBoundingClientRect().height ?? null};
  })`);
  assert.equal(tall[0].childHeight, 100);
  assert.ok(tall[0].valueHeight >= 100 && tall[0].triggerHeight >= 100, 'standalone grows for taller caller content');
  assert.equal(tall[1].childHeight, 100);
  assert.equal(tall[1].overflow, 'hidden');
  assert.ok(tall[1].valueHeight < 100 && tall[1].valueHeight <= tall[1].groupHeight, 'group clips taller bare content to its row');
  assert.ok(Math.abs(tall[1].triggerHeight - tall[1].groupHeight) < 1, 'grouped trigger keeps the group height');
  const bare = contentRoot('tall-standalone');
  await evaluate(`${bare}.querySelector('button').click()`);
  await waitFor(`${bare}.dataset.open === 'true'`);
  assert.equal(await evaluate(`${bare}.querySelector('[role=option] strong').textContent`), 'Bare Editor');
  assert.equal(await evaluate(`${bare}.querySelector('[role=option] .astryx-selector-option')`), null, 'bare renderer has no helper wrapper');
  assert.equal(await evaluate(`${bare}.querySelector('[role=option]').getAttribute('aria-selected')`), 'true');
  await evaluate(`${bare}.querySelector('button').click()`);
  // Selector-closure-17: exercise the actual four named showcase recipes, not replicas.
  const recipe = label => `${controls}.find(button => (button.getAttribute('aria-labelledby') ?? '').split(/\\s+/).some(id => document.getElementById(id)?.textContent === ${JSON.stringify(label)}))`;
  const recipeRoot = label => `${recipe(label)}.closest('.astryx-rich-selector')`;
  const valueText = label => `${recipe(label)}.querySelector('.astryx-rich-selector__value').textContent`;
  const openRecipe = async label => {
    await evaluate(`${recipe(label)}.click()`);
    await waitFor(`${recipeRoot(label)}.dataset.open === 'true'`);
  };
  const chooseRecipe = async (label, text) => {
    await evaluate(`[...${recipeRoot(label)}.querySelectorAll('[role=option]')].find(row => row.textContent.trim() === ${JSON.stringify(text)}).click()`);
    await waitFor(`${recipeRoot(label)}.dataset.open === 'false' && ${valueText(label)} === ${JSON.stringify(text)}`);
  };
  const recipeRows = label => evaluate(`[...${recipeRoot(label)}.querySelectorAll('[role=option]')].map(row => row.textContent.trim())`);
  const headings = await evaluate("[...document.querySelectorAll('#selector-examples h3')].map(node => node.textContent)");
  for (const title of ['Selector', 'Selector — Bottom Sheet', 'Selector — Clearable', 'Selector — Ghost Toolbar']) {
    assert.ok(headings.includes(title), `named recipe ${title} is mounted`);
  }

  // The adapted fruit recipe adds search and disables Mango; keep those limits explicit.
  assert.equal(await evaluate(valueText('Fruit')), 'Select a fruit...');
  await openRecipe('Fruit');
  assert.deepEqual(await recipeRows('Fruit'), ['Apple', 'Banana', 'Orange', 'Mango', 'Pineapple']);
  assert.equal(await evaluate(`${recipeRoot('Fruit')}.querySelectorAll('[role=option]')[3].getAttribute('aria-disabled')`), 'true');
  await chooseRecipe('Fruit', 'Banana');
  await openRecipe('Fruit');
  assert.equal(await evaluate(`${recipeRoot('Fruit')}.querySelector('[aria-selected=true]').textContent.trim()`), 'Banana');
  await chooseRecipe('Fruit', 'Orange');

  // Clear removes the current choice, restores the placeholder and permits reselection.
  assert.equal(await evaluate(valueText('Department')), 'Engineering');
  const departmentClear = `${recipeRoot('Department')}.querySelector('.astryx-rich-selector__clear button')`;
  await evaluate(`${departmentClear}.click()`);
  await waitFor(`${valueText('Department')} === 'Choose a department...' && !${departmentClear}`);
  await openRecipe('Department');
  assert.deepEqual(await recipeRows('Department'), ['Engineering', 'Design', 'Marketing', 'Sales']);
  assert.equal(await evaluate(`${recipeRoot('Department')}.querySelectorAll('[aria-selected=true]').length`), 0);
  await chooseRecipe('Department', 'Design');
  await waitFor(departmentClear);

  // Both selectors share a row with ghost buttons but maintain independent values.
  const toolbar = `${recipe('Calendar view')}.closest('.astryx-rich-selector-field').parentElement`;
  assert.deepEqual(await evaluate(`[...${toolbar}.children].map(node => node.matches('button') ? node.textContent.trim() : node.querySelector('.astryx-rich-selector__value')?.textContent)`), ['Today', 'Week', 'Comfortable', 'Export']);
  assert.deepEqual(await evaluate(`[...${toolbar}.querySelectorAll('.astryx-rich-selector')].map(node => node.dataset.variant)`), ['ghost', 'ghost']);
  assert.deepEqual(await evaluate(`[...${toolbar}.querySelectorAll('.astryx-button')].map(node => node.dataset.variant)`), ['ghost', 'ghost']);
  const {nodes: recipeAX} = await send('Accessibility.getFullAXTree');
  for (const label of ['Calendar view', 'Density']) {
    assert.ok(recipeAX.some(node => !node.ignored && node.role?.value === 'combobox' && node.name?.value === label), `${label} retains an accessible name while its label is hidden`);
  }
  await openRecipe('Calendar view');
  assert.deepEqual(await recipeRows('Calendar view'), ['Day', 'Week', 'Month']);
  await chooseRecipe('Calendar view', 'Month');
  assert.equal(await evaluate(valueText('Density')), 'Comfortable');
  await openRecipe('Density');
  assert.deepEqual(await recipeRows('Density'), ['Compact', 'Comfortable', 'Spacious']);
  await chooseRecipe('Density', 'Compact');
  assert.equal(await evaluate(valueText('Calendar view')), 'Month');
  for (const [label, message] of [['Today', 'Demo: the calendar would jump to today here'], ['Export', 'Demo: an export would start here']]) {
    await evaluate(`[...${toolbar}.querySelectorAll('button')].find(node => node.textContent.trim() === ${JSON.stringify(label)}).click()`);
    await waitFor(`[...document.querySelectorAll('#selector-examples [role=status]')].some(node => node.textContent === ${JSON.stringify(message)})`);
  }

  // Selector-closure-21: actual description, grouped-section and validation recipes.
  for (const title of ['Selector — Option descriptions', 'Selector — Grouped Sections', 'Selector — Validation States']) {
    assert.ok(headings.includes(title), `named recipe ${title} is mounted`);
  }
  const visibilityTriggers = "document.querySelectorAll('#selector-visibility-layouts .astryx-rich-selector__trigger')";
  const visibilityDescriptions = [
    ['Private', 'Only members can access this space and its content.'],
    ['Public', 'Anyone at the company can find and join this space.'],
  ];
  for (const index of [0, 1, 3]) {
    const trigger = `${visibilityTriggers}[${index}]`;
    const root = `${trigger}.closest('.astryx-rich-selector')`;
    // HTMLElement.click() does not perform the focus step of a pointer click.
    // Non-search popovers retain trigger focus rather than moving it into rows.
    await evaluate(`${trigger}.scrollIntoView({block:'center'}); ${trigger}.focus()`);
    assert.ok(await evaluate(`document.activeElement === ${trigger}`), 'description trigger is focused before opening');
    await evaluate(`${trigger}.click()`);
    await waitFor(`${root}.dataset.open === 'true'`);
    assert.ok(await evaluate(`document.activeElement === ${trigger}`), 'non-search popup retains trigger focus');
    assert.deepEqual(await evaluate(`[...${root}.querySelectorAll('[role=option]')].map(row => [
      row.querySelector('.astryx-item__label').textContent,
      row.querySelector('.astryx-item__description').textContent,
    ])`), visibilityDescriptions);
    assert.ok(await evaluate(`[...${root}.querySelectorAll('[role=option]')].every(row => {
      const label = row.querySelector('.astryx-item__label').getBoundingClientRect();
      const desc = row.querySelector('.astryx-item__description').getBoundingClientRect();
      return desc.top >= label.bottom - 1;
    })`), 'popup descriptions remain stacked even inside InputGroup');
    await evaluate(`${root}.querySelectorAll('[role=option]')[1].click()`);
    await waitFor(`${root}.dataset.open === 'false' && ${trigger}.querySelector('.astryx-item__label').textContent === 'Public'`);
    assert.ok(await evaluate(`document.activeElement === ${trigger}`), 'description selection retains focused trigger');
  }
  // The three controlled values are independent; the extra inline demo was untouched.
  assert.deepEqual(await evaluate(`[...${visibilityTriggers}].map(trigger => trigger.querySelector('.astryx-item__label').textContent)`), ['Public', 'Public', 'Private', 'Public']);
  const visibilityGroup = `${visibilityTriggers}[3].closest('.astryx-input-group')`;
  await evaluate(`[...${visibilityGroup}.querySelectorAll('button')].find(button => button.textContent.trim() === 'Save').click()`);
  await waitFor("[...document.querySelectorAll('#selector-examples [role=status]')].some(node => node.textContent === 'Demo: your choice would be saved here')");

  const office = recipeRoot('Office');
  assert.equal(await evaluate(valueText('Office')), 'Choose an office...');
  await openRecipe('Office');
  assert.deepEqual(await evaluate(`[...${office}.querySelectorAll('[role=group]')].map(group => [group.getAttribute('aria-label'), [...group.querySelectorAll('[role=option]')].map(row => row.textContent.trim())])`), [
    ['North America', ['New York', 'San Francisco', 'Seattle']],
    ['Europe', ['London', 'Berlin']],
    ['Asia Pacific', ['Tokyo', 'Singapore']],
  ]);
  await chooseRecipe('Office', 'New York');
  await evaluate(`${recipe('Office')}.focus()`);
  await key('ArrowDown', 40);
  await waitFor(`${office}.dataset.open === 'true'`);
  for (let step = 0; step < 3; step++) await key('ArrowDown', 40);
  await waitFor(`document.getElementById(${recipe('Office')}.getAttribute('aria-activedescendant'))?.textContent.trim() === 'London'`);
  await key('Enter', 13);
  await waitFor(`${office}.dataset.open === 'false' && ${valueText('Office')} === 'London'`);
  await openRecipe('Office');
  assert.equal(await evaluate(`${office}.querySelector('[aria-selected=true]').textContent.trim()`), 'London');
  await chooseRecipe('Office', 'Singapore');

  const validation = `${controls}.filter(button => ['error','warning','success'].includes(button.parentElement.dataset.status) && button.parentElement.dataset.variant === 'input')`;
  assert.deepEqual(await evaluate(`${validation}.map(button => [button.parentElement.dataset.status, button.querySelector('.astryx-rich-selector__value').textContent])`), [
    ['error', 'Choose a role...'], ['warning', 'Viewer'], ['success', 'Admin'],
  ]);
  for (let index = 0; index < 3; index++) {
    const trigger = `${validation}[${index}]`;
    const root = `${trigger}.closest('.astryx-rich-selector')`;
    await evaluate(`${trigger}.click()`);
    await waitFor(`${root}.dataset.open === 'true'`);
    assert.deepEqual(await evaluate(`[...${root}.querySelectorAll('[role=option]')].map(row => row.textContent.trim())`), ['Admin', 'Editor', 'Viewer']);
    await evaluate(`${root}.querySelectorAll('[role=option]')[1].click()`);
    await waitFor(`${root}.dataset.open === 'false' && ${trigger}.querySelector('.astryx-rich-selector__value').textContent === 'Editor'`);
    assert.equal(await evaluate(`${trigger}.getAttribute('aria-invalid')`), index === 0 ? 'true' : null, 'selection does not rewrite caller-owned severity');
    const descriptions = await evaluate(`(${trigger}.getAttribute('aria-describedby') ?? '').split(/\\s+/).filter(Boolean).map(id => document.getElementById(id)?.textContent)`);
    assert.deepEqual(descriptions, [['Please select a role'], ['Viewer has limited access'], []][index]);
  }

  // Compact touch is automated CDP emulation, not a manual device check.
  await send('Emulation.setDeviceMetricsOverride', {width: 390, height: 844, deviceScaleFactor: 1, mobile: true});
  await send('Emulation.setTouchEmulationEnabled', {enabled: true, maxTouchPoints: 1});
  try {
    assert.equal(await evaluate(valueText('Team')), 'Choose a team');
    await openRecipe('Team');
    const team = recipeRoot('Team');
    await waitFor(`${team}.querySelector('dialog[open] [role=listbox]')`);
    assert.equal(await evaluate(`${team}.dataset.sheet`), 'true');
    assert.deepEqual(await recipeRows('Team'), ['Design', 'Engineering', 'Marketing', 'Operations']);
    assert.equal(await evaluate(`${team}.querySelector('[role=listbox]').getAttribute('aria-multiselectable')`), null);
    await chooseRecipe('Team', 'Engineering');
    await openRecipe('Team');
    assert.equal(await evaluate(`${team}.querySelectorAll('[aria-selected=true]').length`), 1);
    assert.equal(await evaluate(`${team}.querySelector('[aria-selected=true]').textContent.trim()`), 'Engineering');
    await chooseRecipe('Team', 'Design');
  } finally {
    await send('Emulation.setTouchEmulationEnabled', {enabled: false});
    await send('Emulation.clearDeviceMetricsOverride');
  }
  assert.deepEqual(exceptions, []);
  console.log('Selector closure: contracts, content, announcements and four named showcase recipes passed');
});
