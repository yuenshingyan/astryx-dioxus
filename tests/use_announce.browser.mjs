// Exercises the production eval bridge in a real native-dialog DOM. Node 22+, Chrome CDP.
import {readFile} from 'node:fs/promises';
import {withTarget} from './card_metrics.mjs';

const source = (await Promise.all([
  'use_announce.js', 'modal_announce.js', 'announce_transition.js',
].map(file => readFile(new URL(`../src/hooks/use_announce/${file}`, import.meta.url), 'utf8')))).join('\n');

async function contracts(source) {
  const equal = (actual, expected, label) => {
    if (actual !== expected) throw new Error(`${label}: expected ${expected}, got ${actual}`);
  };
  let serial = 0;
  const frames = new Map(), timers = new Map();
  window.requestAnimationFrame = callback => { frames.set(++serial, callback); return serial; };
  window.cancelAnimationFrame = id => frames.delete(id);
  window.setTimeout = (callback, delay) => {
    equal(delay, 2000, 'stale status duration');
    timers.set(++serial, callback);
    return serial;
  };
  window.clearTimeout = id => timers.delete(id);
  const drain = queue => {
    const callbacks = [...queue.values()];
    queue.clear();
    for (const callback of callbacks) callback();
  };
  const frame = () => drain(frames);
  const settle = () => { frame(); frame(); };
  const region = (host, priority = 'polite') => host.querySelector(
    `:scope > [data-astryx-${host === document.body ? '' : 'modal-'}live-region="${priority}"]`,
  );
  const text = (host = document.body, priority) => region(host, priority)?.textContent;
  const element = (parent, tag = 'button') => parent.appendChild(document.createElement(tag));
  const AsyncFunction = Object.getPrototypeOf(async function () {}).constructor;
  let owners = 0;
  const mount = async anchor => {
    anchor.id = `announce-owner-${++owners}`;
    let receive;
    const task = new AsyncFunction('dioxus', source)({recv: () => new Promise(resolve => { receive = resolve; })});
    const post = async value => { receive(value); await Promise.resolve(); };
    await post(anchor.id);
    return {
      announce: (message, priority = 'polite', hasReplace = false) => post([message, priority, hasReplace]),
      drop: async () => { await post(false); await task; },
    };
  };

  const body = document.body;
  const first = await mount(element(body));
  const second = await mount(element(body));
  const polite = region(body), assertive = region(body, 'assertive');
  for (const [target, priority, role] of [[polite, 'polite', 'status'], [assertive, 'assertive', 'alert']]) {
    equal(target.textContent, '', `${priority} mounts empty`);
    equal(target.getAttribute('role'), role, `${priority} role`);
    equal(target.getAttribute('aria-live'), priority, `${priority} live semantics`);
    equal(target.getAttribute('aria-atomic'), 'true', `${priority} atomic semantics`);
  }
  await first.announce('Loading', 'polite', true);
  await second.announce('Three results');
  await second.announce('Loading');
  await first.announce('Could not save', 'assertive', true);
  await second.announce('Saved changes');
  await second.announce('Saved changes');
  equal(text(), '', 'the joined batch waits for the write frame');
  settle();
  equal(text(), 'Loading Three results Saved changes', 'ordered dedupe retains another owner’s duplicate');
  equal(text(body, 'assertive'), 'Could not save', 'replacement uses its own priority');
  await first.announce('Retrying', 'polite', true);
  await first.announce('Retry failed', 'assertive', true);
  await second.announce('Offline', 'assertive');
  frame();
  equal(text(), '', 'unshared replaced text does not write to the old priority');
  equal(text(body, 'assertive'), 'Retry failed Offline', 'assertive outcomes join');
  await first.announce('Ready', 'polite', true);
  equal(text(body, 'assertive'), 'Retry failed Offline', 'replacement does not remove a written body batch');
  await second.announce('Queued');
  await second.announce('');
  settle();
  equal(text(), '', 'empty message clears the entire selected pending channel');
  equal(text(body, 'assertive'), 'Retry failed Offline', 'clear leaves the other priority intact');
  drain(timers);
  equal(text(body, 'assertive'), '', 'old text is removed');
  equal(region(body), polite, 'polite region stays mounted');
  equal(region(body, 'assertive'), assertive, 'assertive region stays mounted');

  // Outcome patterns are caller-supplied strings, not automatic DOM narration.
  for (const [message, priority] of [
    ['12 results', 'polite'],
    ['No results', 'polite'],
    ['Loading results', 'polite'],
    ['Changes saved', 'polite'],
    ['Email address is required', 'assertive'],
  ]) {
    await first.announce(message, priority, true);
    equal(text(body, priority), '', `${message}: waits for a text-change frame`);
    settle();
    equal(text(body, priority), message, `${message}: outcome delivered to requested channel`);
    equal(timers.size, 1, `${message}: exactly one two-second cleanup scheduled`);
    drain(timers);
    equal(text(body, priority), '', `${message}: stale status cleared`);
    equal(region(body), polite, `${message}: original polite node retained`);
    equal(region(body, 'assertive'), assertive, `${message}: original assertive node retained`);
  }

  // Already-labeled content must be left to its accessible name. The hook is
  // imperative: it does not watch content and announce it a second time.
  const labeled = element(body);
  labeled.textContent = 'Save';
  labeled.setAttribute('aria-label', 'Save changes');
  labeled.focus();
  labeled.textContent = 'Saved';
  labeled.setAttribute('aria-label', 'Changes saved');
  await Promise.resolve();
  settle();
  equal(labeled.getAttribute('aria-label'), 'Changes saved', 'existing accessible name supplies the outcome');
  equal(text(), '', 'already-labeled content is not automatically duplicated in polite region');
  equal(text(body, 'assertive'), '', 'already-labeled content is not automatically duplicated in assertive region');
  equal(timers.size, 0, 'no announcement cleanup scheduled for labeled content alone');

  const outer = element(body, 'dialog');
  const outerButton = element(outer);
  outer.showModal();
  const outerOwner = await mount(outerButton);
  const outerRegion = region(outer);
  equal(text(outer), '', 'modal region mounts empty');
  equal(text(outer, 'assertive'), '', 'modal assertive region mounts empty');
  await outerOwner.announce('Inside modal');
  await first.announce('Outside modal');
  settle();
  equal(text(outer), 'Inside modal', 'modal owner uses internal live region');
  equal(text(), 'Outside modal', 'outside owner only writes to the body, even while isolated');
  drain(timers);

  const inner = element(body, 'dialog');
  const innerAnchor = element(inner);
  const innerOwner = await mount(innerAnchor);
  inner.showModal();
  await innerOwner.announce('Nested dialog closed');
  frame();
  equal(text(inner), 'Nested dialog closed', 'nested dialog gets its own write');
  inner.close();
  await innerOwner.drop();
  inner.remove();
  frame();
  equal(text(inner), '', 'dismissal removes the unexposed write from the departing region');
  equal(text(outer), '', 'forwarded text waits for the destination write');
  settle();
  equal(text(outer), 'Nested dialog closed', 'unexposed text survives dismissal and caller disposal');
  equal(text(), '', 'forwarding prefers the revealed modal over the body');
  equal(region(outer), outerRegion, 'reuses the outer modal region');
  drain(timers);

  const closing = element(body, 'dialog');
  const closingOwner = await mount(element(closing));
  closing.showModal();
  await closingOwner.announce('Draft status', 'polite', true);
  closing.close();
  frame();
  await closingOwner.announce('Final status', 'assertive', true);
  settle();
  equal(text(outer), '', 'replace can still withdraw a receipt forwarded before the write');
  equal(text(outer, 'assertive'), 'Final status', 'a closing owner can still report its outcome');
  await closingOwner.drop();
  drain(timers);

  outer.setAttribute('aria-hidden', 'true');
  outer.inert = true;
  await outerOwner.announce('Waiting', 'assertive', true);
  await outerOwner.announce('Saved after exit', 'polite', true);
  await outerOwner.announce('Canceled status', 'assertive');
  await outerOwner.announce('', 'assertive');
  settle();
  equal(text(), '', 'exit words wait while native isolation still blocks the body');
  outer.close();
  await Promise.resolve();
  settle();
  equal(text(), 'Saved after exit', 'closing releases only the current, uncleared status');
  equal(text(body, 'assertive'), '', 'held urgent status was replaced or cleared');
  equal(text(outer), '', 'no held text left in the hidden modal');
  drain(timers);

  await first.drop();
  await second.drop();
  await outerOwner.drop();
  equal(frames.size, 0, 'no outstanding writes');
  equal(timers.size, 0, 'no outstanding text clears');
  equal(region(body), polite, 'polite region survives disposal of every caller');
  equal(region(body, 'assertive'), assertive, 'assertive region survives disposal of every caller');
}

await withTarget(({evaluate}) => evaluate(`(${contracts})(${JSON.stringify(source)})`));
console.log('useAnnounce browser contracts passed');
