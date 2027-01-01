// Execute the real hook/Dialog/TabList owners; observe, but do not replace, their sink.
import assert from 'node:assert/strict';
import {withTarget} from './card_metrics.mjs';

assert.ok(process.env.RUNTIME_WARNINGS_URL, 'Set RUNTIME_WARNINGS_URL to the compiled Rust example');
const profile = process.env.WARNING_PROFILE ?? 'debug';
assert.ok(['debug', 'release'].includes(profile), 'WARNING_PROFILE must be debug or release');
const isDev = profile === 'debug';
await withTarget(async ({send, evaluate, waitFor, exceptions}) => {
  await send('Page.addScriptToEvaluateOnNewDocument', {source: `
    window.__ownerWarnings = [];
    const original = console.warn;
    console.warn = function(...args) {
      if (typeof args[0] === 'string' && /^(WarningProbe: |Dialog: open dialog has no accessible name|TabList: role=)/.test(args[0])) {
        window.__ownerWarnings.push(args[0]);
      }
      return original.apply(this, args);
    };
  `});
  await send('Page.bringToFront');
  await send('Page.navigate', {url: process.env.RUNTIME_WARNINGS_URL});
  await waitFor(`Boolean(document.getElementById('warning-owner'))`);
  const click = id => evaluate(`document.getElementById(${JSON.stringify(id)}).click()`);
  const frames = () => evaluate(`new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))`);
  const warnings = () => evaluate(`window.__ownerWarnings`);
  const count = async prefix => (await warnings()).filter(message => message.startsWith(prefix)).length;
  const expectCount = async (prefix, expected, label) => {
    await frames();
    assert.equal(await count(prefix), isDev ? expected : 0, label);
  };
  await frames();
  assert.deepEqual(await warnings(), [], 'valid/false/closed owners do not diagnose');

  await click('toggle-warning'); await waitFor(`document.getElementById('warning-condition').textContent === 'true'`);
  await expectCount('WarningProbe:', 1, 'first committed true condition warns');
  await click('change-message'); await waitFor(`document.getElementById('warning-message').textContent === 'Second'`);
  await expectCount('WarningProbe:', 1, 'a changed message does not reset the mount latch');
  await click('toggle-warning'); await waitFor(`document.getElementById('warning-condition').textContent === 'false'`);
  await click('toggle-warning'); await waitFor(`document.getElementById('warning-condition').textContent === 'true'`);
  await expectCount('WarningProbe:', 1, 'a false interval does not reset a consumed warning');

  await click('tabs-navigation'); await waitFor(`Boolean(document.querySelector('#warnings-tabs > nav'))`);
  await click('tabs-button'); await waitFor(`document.getElementById('non-tab')?.tagName === 'BUTTON'`);
  await expectCount('TabList:', 0, 'navigation allows non-tab content');
  await click('tabs-panels'); await waitFor(`Boolean(document.querySelector('#warnings-tabs [role=tablist]'))`);
  await expectCount('TabList:', 1, 'the asserted tablist diagnoses committed non-tab content');
  if (isDev) assert.ok((await warnings()).some(message => message.includes('strip contains a <button>')));
  await click('tabs-span'); await waitFor(`document.getElementById('non-tab')?.tagName === 'SPAN'`);
  await expectCount('TabList:', 1, 'the content key survives a changed offending tag');
  await click('tabs-valid'); await waitFor(`!document.getElementById('non-tab')`);
  await click('tabs-button'); await waitFor(`Boolean(document.getElementById('non-tab'))`);
  await expectCount('TabList:', 1, 'removing and readding invalid content does not reset its owner');

  const open = async () => { await click('dialog-open'); await waitFor(`Boolean(document.querySelector('dialog[open]'))`); };
  const close = async () => { await click('dialog-close'); await waitFor(`!document.querySelector('dialog[open]')`); };
  await click('dialog-header'); await open();
  await expectCount('Dialog:', 0, 'a rendered header supplies the name');
  await close(); await click('dialog-empty-label'); await open();
  await expectCount('Dialog:', 0, 'an explicit empty label preserves the source guard contract');
  await close(); await click('dialog-inline'); await click('dialog-unnamed');
  await click('dialog-open'); await waitFor(`Boolean(document.querySelector('div.astryx-dialog:not([hidden])'))`);
  await expectCount('Dialog:', 0, 'inline preview does not issue the modal guardrail');
  await click('dialog-close'); await waitFor(`Boolean(document.querySelector('div.astryx-dialog[hidden]'))`);
  await click('dialog-modal'); await open();
  await expectCount('Dialog:', 1, 'an open unnamed modal diagnoses after commit');
  await close(); await click('dialog-inline'); await click('dialog-modal'); await open();
  await expectCount('Dialog:', 1, 'controller replacement does not reset the component diagnostic owner');
  await close();

  await click('toggle-owner'); await waitFor(`!document.getElementById('warning-owner')`);
  await click('toggle-owner'); await waitFor(`Boolean(document.getElementById('warning-owner'))`);
  await click('toggle-warning'); await waitFor(`document.getElementById('warning-condition').textContent === 'true'`);
  await expectCount('WarningProbe:', 2, 'remount creates a new hook diagnostic owner');
  await click('tabs-button'); await waitFor(`Boolean(document.getElementById('non-tab'))`);
  await expectCount('TabList:', 2, 'remount creates a new tab-content diagnostic owner');
  await open(); await expectCount('Dialog:', 2, 'remount creates a new dialog diagnostic owner');
  await close(); await click('toggle-owner'); await waitFor(`!document.getElementById('warning-owner')`);
  assert.deepEqual(exceptions, []);
  console.log(`Runtime warning owners (${profile}): hook latch, per-owner keys, naming/role guards, controller replacement, remount and release silence passed.`);
});
