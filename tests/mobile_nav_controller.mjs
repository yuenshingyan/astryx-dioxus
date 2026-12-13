import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {runInNewContext} from 'node:vm';

const source = await readFile(new URL('../src/mobile_nav/mobile_nav.js', import.meta.url), 'utf8');

// Exercise the actual controller without assuming the browser restores focus on close.
async function mount({nativeRestore = false, startsOpen = false, placement, coarse = false, animated = false} = {}) {
  const document = {body: {focus: () => assert.fail('must not focus the body')}};
  const focusCalls = [];
  const makeOpener = name => ({
    isConnected: true,
    focus() {
      assert.equal(dialog.open, false, 'the opener is inert until the dialog closes');
      focusCalls.push(name);
      document.activeElement = this;
    },
  });
  const opener = makeOpener('opener');
  const nextOpener = makeOpener('next opener');
  let finishSlide;
  let cancelSlide;
  const finished = new Promise((resolve, reject) => { finishSlide = resolve; cancelSlide = reject; });
  const timers = new Map();
  let nextTimer = 0;
  const panel = {getAnimations: () => animated ? [{
    animationName: 'astryx-mobile-nav-slide-in', playState: 'running', finished,
  }] : []};
  document.defaultView = {
    matchMedia: () => ({matches: coarse}),
    setTimeout(callback, delay) {
      assert.equal(delay, 550, 'entry hold has the source-derived safety cap');
      timers.set(++nextTimer, callback);
      return nextTimer;
    },
    clearTimeout: timer => timers.delete(timer),
  };
  let nativeOpener;
  const dialog = Object.assign(new EventTarget(), {
    ownerDocument: document,
    dataset: {open: String(startsOpen), ...(placement ? {side: placement.side ?? 'auto'} : {})},
    id: 'navigation',
    isConnected: true,
    open: false,
    contains: node => node === panel,
    firstElementChild: panel,
    showModal() {
      this.sideAtShowModal = this.dataset.resolvedSide;
      nativeOpener = document.activeElement;
      this.open = true;
      document.activeElement = panel;
    },
    close() {
      this.open = false;
      document.activeElement = nativeRestore ? nativeOpener : document.body;
    },
  });
  if (placement) {
    const trigger = {
      isConnected: true,
      getBoundingClientRect: () => ({left: placement.center - 10, width: 20}),
      getAttribute: () => 'other navigation extra',
    };
    Object.assign(opener, trigger);
    document.querySelectorAll = () => placement.hasTrigger === false ? [] : [trigger];
    document.defaultView = {
      innerWidth: 1000,
      getComputedStyle: () => ({direction: placement.direction}),
      matchMedia: () => ({matches: false}),
    };
  }
  document.activeElement = placement?.focused === false ? document.body : opener;
  document.querySelector = () => dialog;
  let mutate;
  let receive;
  let disconnected = false;
  const requests = [];
  const run = runInNewContext(`(async () => { ${source} })()`, {
    document,
    AbortController,
    CSS: {escape: id => id},
    dioxus: {
      recv: () => new Promise(resolve => { receive = resolve; }),
      send: value => requests.push(value),
    },
    MutationObserver: class {
      constructor(callback) { mutate = callback; }
      observe() {}
      disconnect() { disconnected = true; }
    },
  });
  receive('drawer');
  await new Promise(setImmediate);
  return {
    document, dialog, focusCalls, requests, opener, nextOpener, panel, timers,
    finishSlide, cancelSlide,
    pointer(type, {target = dialog, pointerId = 1, detail = 1, button = 0} = {}) {
      const event = new Event(type, {bubbles: true, cancelable: true});
      Object.defineProperties(event, {
        target: {value: target}, pointerId: {value: pointerId},
        detail: {value: detail}, button: {value: button},
      });
      dialog.dispatchEvent(event);
      return event.defaultPrevented;
    },
    setOpen(open) {
      dialog.dataset.open = String(open);
      mutate();
    },
    cancel(target = dialog) {
      const event = new Event('cancel', {bubbles: true, cancelable: true});
      // Node's EventTarget has no DOM ancestry; deliver the event as seen on the dialog.
      Object.defineProperty(event, 'target', {value: target});
      dialog.dispatchEvent(event);
      return event.defaultPrevented;
    },
    async unmount() {
      dialog.isConnected = false;
      receive();
      await run;
      assert.equal(disconnected, true);
      assert.equal(dialog.open, false);
      assert.equal(this.cancel(), false, 'teardown removes the cancel listener');
    },
  };
}

{
  const nav = await mount({startsOpen: true});
  assert.equal(nav.document.activeElement, nav.panel);
  assert.equal(nav.cancel({}), false, 'a descendant cancel is not a drawer close request');
  assert.deepEqual(nav.requests, []);
  assert.equal(nav.cancel(), true, 'the native cancel cannot bypass controlled state');
  assert.deepEqual(nav.requests, [true]);
  assert.equal(nav.dialog.open, true, 'the caller may decline the close request');
  assert.equal(nav.document.activeElement, nav.panel);
  nav.setOpen(true);
  nav.setOpen(false);
  assert.equal(nav.document.activeElement, nav.opener);
  assert.deepEqual(nav.focusCalls, ['opener']);

  nav.document.activeElement = nav.nextOpener;
  nav.setOpen(true);
  await nav.unmount();
  assert.equal(nav.document.activeElement, nav.nextOpener);
  assert.deepEqual(nav.focusCalls, ['opener', 'next opener']);
}

{
  const nav = await mount({startsOpen: true, nativeRestore: true});
  nav.setOpen(false);
  assert.equal(nav.document.activeElement, nav.opener);
  assert.deepEqual(nav.focusCalls, [], 'do not refocus when native restoration succeeded');
  await nav.unmount();
}

{
  const nav = await mount({startsOpen: true});
  nav.opener.isConnected = false;
  nav.setOpen(false);
  assert.deepEqual(nav.focusCalls, [], 'do not focus a detached opener');
  nav.setOpen(true); // No opener this time: the document body has focus.
  nav.setOpen(false);
  assert.deepEqual(nav.focusCalls, []);
  await nav.unmount();
}

// The real controller must resolve before showModal, including unfocused touch
// triggers and the exact midpoint (inline-end in either direction).
for (const direction of ['ltr', 'rtl']) {
  for (const focused of [true, false]) {
    for (const center of [100, 500, 900]) {
      const expected = (direction === 'rtl' ? center > 500 : center < 500) ? 'start' : 'end';
      const nav = await mount({startsOpen: true, placement: {direction, focused, center}});
      assert.equal(nav.dialog.sideAtShowModal, expected, `${direction}, focused=${focused}, center=${center}`);
      nav.setOpen(false);
      nav.opener.getBoundingClientRect = () => ({left: 990 - center, width: 20});
      nav.setOpen(true);
      const reopened = focused && center !== 500 ? (expected === 'start' ? 'end' : 'start') : expected;
      assert.equal(nav.dialog.sideAtShowModal, reopened, 'reopening recomputes the focused trigger position');
      await nav.unmount();
    }
  }
  const nav = await mount({startsOpen: true, placement: {direction, focused: false, hasTrigger: false}});
  assert.equal(nav.dialog.sideAtShowModal, 'end', 'no trigger defaults to logical end');
  await nav.unmount();
}
for (const side of ['start', 'end']) {
  const nav = await mount({startsOpen: true, placement: {direction: 'rtl', center: 100, side}});
  assert.equal(nav.dialog.dataset.side, side);
  assert.equal(nav.dialog.sideAtShowModal, undefined, 'explicit side bypasses auto resolution');
  await nav.unmount();
}

// A backdrop press requests dismissal but cannot close a caller-controlled drawer.
{
  const nav = await mount({startsOpen: true});
  nav.pointer('pointerdown', {target: nav.panel});
  nav.pointer('click');
  assert.deepEqual(nav.requests, [], 'a press originating in content is not backdrop dismissal');
  nav.pointer('pointerdown');
  nav.pointer('click');
  assert.deepEqual(nav.requests, [true], 'backdrop requests dismissal exactly once');
  assert.equal(nav.dialog.open, true, 'backdrop cannot bypass caller state');
  nav.setOpen(false);
  assert.deepEqual(nav.focusCalls, ['opener'], 'focus returns only after native close');
  await nav.unmount();
}

// Production controller event handling, with only animation completion and time mocked.
for (const release of ['finish', 'cancel', 'cap', 'close', 'unmount']) {
  const nav = await mount({startsOpen: true, coarse: true, animated: true});
  assert.equal(nav.dialog.dataset.entering, '', `${release}: coarse entry is held`);
  assert.equal(nav.pointer('pointerdown'), true);
  assert.equal(nav.pointer('pointermove'), true, 'entry drag is swallowed');
  assert.equal(nav.pointer('click'), true, 'physical click during entry is swallowed');
  assert.equal(nav.pointer('click', {target: nav.panel, detail: 0}), false,
    'keyboard/AT-style pointer-independent activation remains available');
  assert.equal(nav.cancel(), true, 'native keyboard cancel remains a controlled request');
  assert.deepEqual(nav.requests, [true], 'held pointer input did not request dismissal');
  if (release === 'finish') nav.finishSlide();
  if (release === 'cancel') nav.cancelSlide(new Error('animation canceled'));
  if (release === 'cap') [...nav.timers.values()][0]();
  if (release === 'close') nav.setOpen(false);
  if (release === 'unmount') await nav.unmount();
  await new Promise(setImmediate);
  assert.equal(nav.dialog.dataset.entering, undefined, `${release}: hold released`);
  assert.equal(nav.timers.size, 0, `${release}: timer cleaned up`);
  if (['finish', 'cancel', 'cap'].includes(release)) {
    assert.equal(nav.pointer('pointermove'), true, 'drag begun on shield stays blocked after settling');
    assert.equal(nav.pointer('pointerup'), true);
    assert.equal(nav.pointer('click'), true, 'release cannot click through the removed shield');
    assert.deepEqual(nav.requests, [true]);
    assert.equal(nav.pointer('pointerdown'), false, 'new settled press is live');
    assert.equal(nav.pointer('click'), false);
    assert.deepEqual(nav.requests, [true, true], 'settled backdrop requests dismissal');
  }
  if (release !== 'unmount') await nav.unmount();
}
for (const options of [{coarse: false, animated: true}, {coarse: true, animated: false}]) {
  const nav = await mount({startsOpen: true, ...options});
  assert.equal(nav.dialog.dataset.entering, undefined, 'fine pointer or absent slide has no hold');
  assert.equal(nav.timers.size, 0);
  await nav.unmount();
}

console.log('MobileNav controller: controlled dismissal, focus, placement, coarse entry hold and cleanup passed');
