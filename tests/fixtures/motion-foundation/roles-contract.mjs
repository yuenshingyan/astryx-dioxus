#!/usr/bin/env node
// Contract cases derived from Meta Astryx 476a3153417dbf75c565f7df05b0784e94ddd59e:
// motion/roles.test.ts, resolveMotion.test.ts and the corresponding owner sources.
// Structural DOM/style fixtures drive Rust through web-sys, not a browser compositor.
import assert from 'node:assert/strict';
import {runInNewContext} from 'node:vm';

import {
  formatMotionRoleValue, isMotionRoleId, listMotionRoles, motionRole,
  motionRoleIn, motionRoleOf, motionRoleVariable, parseCssEasing,
  parseMotionRoleValue, registerMotionTable, registerSpringRole,
  isCurve, isSpring, short, resolveMotion, resolveMoveTiming, resolveSettleMs,
  linearEasing, sampleCount, themeTempo, registerSpringsTable, springs,
  registerScrollTable, scroll, DELAYS_CONTENT_TOUCHES_MS, registerTimingTable,
  registerReducedMotionCrossFade, reducedMotionCrossFade, timing, press,
  legacyTiming, loadProbe, roleRegistry, timingModule,
} from '../rust-runtime-contracts/roles.mjs';
import {dampingRatioOf, naturalFrequency, settlingDuration, solveSpring, toSpring} from '../rust-runtime-contracts/math.mjs';
import {
  diagnostics, sharedRealm, reducedMotionMarkProps, setRootReducedMotionMark, themeReducesMotion,
  nodeType, parentAcrossShadow, containsAlongFlatTree, deepActiveElement, shadowHostOf, shadowRootsOutward,
} from '../rust-runtime-contracts/support.mjs';

let cases = 0;
const failures = [];
function test(name, check) {
  cases++;
  try {
    check();
    console.log(`ok ${cases} - ${name}`);
  } catch (error) {
    console.error(`not ok ${cases} - ${name}`, error);
    failures.push(error);
  }
}
// Vitest toBeCloseTo(..., 5) uses this absolute tolerance, not a looser relative one.
function close(actual, expected, digits = 5) {
  assert.ok(Math.abs(actual - expected) < 0.5 * 10 ** -digits, `${actual} != ${expected} (${digits} digits)`);
}

// Only the computed-style boundary is supplied: no replacement motion/formatting engine.
function styled(text = '', extra = {}) {
  const reads = [];
  const element = {
    ownerDocument: {defaultView: {getComputedStyle(target) {
      assert.equal(target, element);
      return {getPropertyValue(name) {
        reads.push(name);
        return name === '--_astryx-motion-tempo' ? text : extra[name] ?? '';
      }};
    }}},
  };
  return {element, reads};
}

test('role IDs, CSS variables and structural leaf guards', () => {
  for (const id of ['sheet.present', 'timing.curves.move', 'table2.row3']) assert.equal(isMotionRoleId(id), true);
  for (const id of ['sheet', 'Sheet.present', 'sheet.', '.sheet.present', 'sheet.bad-name', 'sheet.3row']) {
    assert.equal(isMotionRoleId(id), false);
    assert.throws(() => motionRoleVariable(id), /dotted table path/);
  }
  assert.equal(motionRoleVariable('springs.sheetDetent'), '--motion-springs-sheet-detent');
  assert.equal(motionRoleVariable('timing.curves.move'), '--motion-timing-curves-move');
  for (const value of [null, undefined, 3, [], {response: 0.5}]) assert.equal(isSpring(value), false);
  for (const value of [{response: 0.5, dampingRatio: 0.8}, {duration: 0.5, bounce: 0}, {stiffness: 100, damping: 10}]) assert.equal(isSpring(value), true);
  assert.equal(isCurve([0, 0, 1, 1]), true);
  for (const value of [null, {}, [0, 1], [0, 0, '1', 1]]) assert.equal(isCurve(value), false);
  assert.equal(short(0.15000000000000002), '0.15');
});

test('no allowlist means internal constants, with shared objects untouched', () => {
  const shared = {response: 0.4, dampingRatio: 0.9};
  const table = {present: shared, dismiss: shared, fadeMs: 200, curves: {out: [0, 0, 0.58, 1]}};
  registerMotionTable('contractInternal', table);
  assert.equal(motionRoleOf(table.present), undefined);
  assert.equal(table.dismiss, table.present);
  assert.equal(motionRoleIn(table, 'fadeMs'), undefined);
  assert.equal(motionRoleOf(table.curves.out), undefined);
  assert.equal(listMotionRoles().some(role => role.id.startsWith('contractInternal.')), false);
  for (const value of [null, undefined, 200, 'spring', {}]) assert.equal(motionRoleOf(value), undefined);
  assert.equal(motionRoleIn({}, 'fadeMs'), undefined);
});

test('allowlist, nested exclusion, rename and per-role leaf identities', () => {
  const spring = {response: 0.4, dampingRatio: 0.9};
  const curve = [0, 0, 0.58, 1];
  const table = {
    present: spring, dismiss: spring, fadeMs: 200, notDuration: 7,
    omitted: {duration: 0.4, bounce: 0}, curves: {first: curve, second: curve},
    skip: {hiddenMs: 5}, group: {oldMs: 40, excludedMs: 90},
    array: [spring], empty: null,
  };
  registerMotionTable('contractListed', table, {
    roles: ['present', 'dismiss', 'fadeMs', 'notDuration', 'curves.first', 'curves.second', 'skip.hiddenMs', 'group.renamedMs', 'group.excludedMs'],
    exclude: ['skip', 'group.excludedMs'], rename: {'group.oldMs': 'group.renamedMs'},
  });
  assert.equal(table.present, spring);
  assert.notEqual(table.dismiss, spring);
  assert.deepEqual(table.dismiss, spring);
  assert.equal(Object.isFrozen(table.dismiss), true);
  assert.equal(table.curves.first, curve);
  assert.notEqual(table.curves.second, curve);
  assert.deepEqual(table.curves.second, curve);
  assert.equal(Object.isFrozen(table.curves.second), true);
  assert.equal(motionRoleOf(table.present).id, 'contractListed.present');
  assert.equal(motionRoleOf(table.dismiss).id, 'contractListed.dismiss');
  assert.equal(motionRoleIn(table.group, 'oldMs'), motionRole('contractListed.group.renamedMs'));
  assert.equal(motionRole('contractListed.group.oldMs'), undefined);
  for (const [group, key] of [[table, 'notDuration'], [table, 'omitted'], [table.skip, 'hiddenMs'], [table.group, 'excludedMs']]) assert.equal(motionRoleIn(group, key), undefined);
  assert.equal(motionRoleOf(table.omitted), undefined);
  const role = motionRoleOf(table.present);
  registerMotionTable('contractListed', table, {roles: []});
  assert.equal(motionRoleOf(table.present), role);
  assert.equal(motionRoleIn(table, 'fadeMs').kind, 'duration');
  assert.equal(motionRoleOf(table.curves.second).kind, 'curve');
  const crossTable = {copy: spring};
  registerMotionTable('contractCross', crossTable, {roles: ['copy']});
  assert.notEqual(crossTable.copy, spring);
  assert.deepEqual(crossTable.copy, spring);
  assert.equal(motionRoleOf(spring), role);
  for (const id of ['Bad', 'bad.id', 'bad-id', '']) assert.throws(() => registerMotionTable(id, {}), /camelCase word/);
});

test('row registration is identity-preserving and idempotent; listing is sorted and detached', () => {
  const leaf = {duration: 0.5, bounce: 0.15};
  assert.equal(registerSpringRole('contractRow.settle', leaf), leaf);
  const role = motionRoleOf(leaf);
  registerSpringRole('contractRow.settle', leaf);
  assert.equal(motionRoleOf(leaf), role);
  assert.equal(motionRole('contractRow.settle'), role);
  assert.deepEqual(role, {id: 'contractRow.settle', kind: 'spring', variable: '--motion-contract-row-settle', value: leaf});
  assert.throws(() => registerSpringRole('invalid', leaf), /dotted table path/);
  const roles = listMotionRoles();
  const ids = roles.map(value => value.id);
  assert.deepEqual(ids, [...ids].sort());
  roles.length = 0;
  assert.ok(listMotionRoles().length > 0);
});

const springNames = [
  'fingerTracking', 'emphasis', 'settle', 'quickChange', 'viewChange', 'timedChange',
  'stateChange', 'directChange', 'menuOpen', 'menuClose', 'subMenuOpen', 'subMenuBack',
  'sheetDismissSwipe', 'contextMenuLift', 'contextMenuDismiss', 'contextMenuMorph',
  'sliderRelease', 'sliderLift', 'sliderDrop',
];

test('UIKit role rows are exact; all other measured springs and scroll values stay internal', () => {
  assert.equal(listMotionRoles().filter(role => role.id.startsWith('springs.')).length, 19);
  registerSpringsTable();
  registerSpringsTable();
  assert.deepEqual(listMotionRoles().filter(role => role.id.startsWith('springs.')).map(role => role.id), springNames.map(name => `springs.${name}`).sort());
  for (const [name, leaf] of Object.entries(springs)) {
    if (springNames.includes(name)) {
      assert.equal(motionRoleOf(leaf).id, `springs.${name}`);
      assert.equal(motionRoleOf(leaf).value, leaf);
    } else assert.equal(motionRoleOf(leaf), undefined, name);
  }
  // The first table registration may refresh records; the second must not.
  const after = springNames.map(name => motionRoleOf(springs[name]));
  registerSpringsTable();
  after.forEach((role, index) => assert.equal(motionRoleOf(springs[springNames[index]]), role));
  assert.notEqual(springs.sheetPresent, springs.viewChange);
  assert.deepEqual(springs.sheetPresent, springs.viewChange);
  registerScrollTable();
  registerScrollTable();
  assert.equal(motionRoleOf(scroll.bounce), undefined);
  assert.equal(motionRoleIn(scroll, 'delaysContentTouchesMs'), undefined);
  assert.equal(DELAYS_CONTENT_TOUCHES_MS, 150);
  assert.equal(scroll.delaysContentTouchesMs, DELAYS_CONTENT_TOUCHES_MS);
  assert.equal(listMotionRoles().some(role => role.id.startsWith('scroll.')), false);
});

// A fresh WASM instance has an independent Rust registry and timing table.
for (const order of ['fade-first', 'table-first']) {
  const wasm = await loadProbe();
  const registry = roleRegistry(wasm);
  const module = timingModule(wasm);
  test(`timing registration ${order}: stable curve identity and mandatory non-role 200ms fade`, () => {
    assert.deepEqual(registry.listMotionRoles(), []);
    const {timing: table, reducedMotionCrossFade: fade} = module;
    assert.equal(table.curves.move, fade.curve);
    if (order === 'fade-first') {
      module.registerReducedMotionCrossFade();
      assert.deepEqual(registry.listMotionRoles().map(role => role.id), ['timing.curves.move']);
      const role = registry.motionRoleOf(fade.curve);
      module.registerReducedMotionCrossFade();
      assert.equal(registry.motionRoleOf(fade.curve), role);
      module.registerTimingTable();
    } else {
      module.registerTimingTable();
      const role = registry.motionRoleOf(table.curves.move);
      module.registerTimingTable();
      assert.equal(registry.motionRoleOf(table.curves.move), role);
      module.registerReducedMotionCrossFade();
    }
    assert.deepEqual(registry.listMotionRoles().map(role => role.id), [
      'timing.curves.entrance', 'timing.curves.exit', 'timing.curves.move',
      'timing.curves.viewChange', 'timing.stateChangeMs',
    ]);
    assert.equal(table.curves.move, fade.curve);
    assert.equal(registry.motionRoleOf(fade.curve).id, 'timing.curves.move');
    assert.equal(registry.motionRoleIn(table.curves, 'move').value, fade.curve);
    assert.equal(fade.durationMs, 200);
    assert.equal(table.reducedMotionCrossFadeMs, 200);
    for (const key of ['reducedMotionCrossFadeMs', 'keyboardNotificationMs', 'navigationBarHideShowMs']) assert.equal(registry.motionRoleIn(table, key), undefined);
    assert.equal(registry.motionRoleIn(fade, 'durationMs'), undefined);
    for (const key of Object.keys(table.press)) assert.equal(registry.motionRoleIn(table.press, key), undefined);
  });
}

registerTimingTable();
registerReducedMotionCrossFade();

test('CSS forms preserve original values and five-digit spring round-trip precision', () => {
  assert.equal(formatMotionRoleValue('spring', {response: 0.5, dampingRatio: 0.85}), '0.5s 0.15');
  assert.equal(formatMotionRoleValue('duration', 250), '250ms');
  assert.equal(formatMotionRoleValue('curve', [0.42, 0, 0.58, 1]), 'cubic-bezier(0.42, 0, 0.58, 1)');
  for (const role of listMotionRoles()) {
    const text = formatMotionRoleValue(role.kind, role.value);
    const back = parseMotionRoleValue(role.kind, text);
    assert.notEqual(back, null, `${role.id}: ${text}`);
    if (role.kind === 'spring') {
      const a = toSpring(role.value), b = toSpring(back);
      close(naturalFrequency(b) / naturalFrequency(a), 1);
      close(dampingRatioOf(b), dampingRatioOf(a));
    } else assert.deepEqual(back, role.value);
  }
  const variables = listMotionRoles().map(role => role.variable);
  assert.equal(new Set(variables).size, variables.length);
});

test('formatting rejects invalid durations, curves and springs that never settle', () => {
  for (const value of [-1, NaN, Infinity, '200', null]) assert.throws(() => formatMotionRoleValue('duration', value), /finite.*≥ 0/);
  for (const value of [[2, 0, 0.5, 1], [0, 0, -1, 1]]) assert.throws(() => formatMotionRoleValue('curve', value), /x1 and x2/);
  for (const value of [[0, NaN, 1, 1], [0, 0, 1, Infinity], [0, 1], {}]) assert.throws(() => formatMotionRoleValue('curve', value), /four finite numbers/);
  assert.throws(() => formatMotionRoleValue('spring', {response: 0.5}), /spring is/);
  for (const never of [
    {duration: 0.5, bounce: 1}, {duration: 0.5, bounce: 1.5},
    {response: 0.5, dampingRatio: 0}, {mass: 1, stiffness: 100, damping: 0},
  ]) assert.throws(() => formatMotionRoleValue('spring', never), /must settle/);
});

test('CSS parsing: units, exponents, whitespace, bounds and invalid easing cases', () => {
  for (const text of ['', 'fast', '0.5s 1', '0s 0', '-0.4s 0', '.4s -1', '.4s 1.5', '400ms 0.2', '0.4s', '0.4s 0.2 junk']) assert.equal(parseMotionRoleValue('spring', text), null, text);
  assert.deepEqual(parseMotionRoleValue('spring', '0.4s 0.2'), {duration: 0.4, bounce: 0.2});
  assert.deepEqual(parseMotionRoleValue('spring', ' 4e-1s\t-0.2 '), {duration: 0.4, bounce: -0.2});
  assert.equal(parseMotionRoleValue('duration', ' 0.3s '), 300);
  assert.equal(parseMotionRoleValue('duration', '0ms'), 0);
  assert.equal(parseMotionRoleValue('duration', '2e2ms'), 200);
  for (const text of ['', '-1ms', 'fast', '200', '2 ms', '1MS', 'NaNms', 'Infinitys']) assert.equal(parseMotionRoleValue('duration', text), null, text);
  assert.deepEqual(parseMotionRoleValue('curve', ' cubic-bezier(0.24, 1, 0.4, 1) '), [0.24, 1, 0.4, 1]);
  assert.deepEqual(parseMotionRoleValue('curve', 'cubic-bezier(0, -2, 1, 3)'), [0, -2, 1, 3]);
  for (const text of ['', 'ease-in', 'cubic-bezier(2, 0, 0.5, 1)', 'cubic-bezier(0, 0, -0.5, 1)', 'cubic-bezier(0, 1, 1)', 'cubic-bezier(0, NaN, 1, 1)']) assert.equal(parseMotionRoleValue('curve', text), null, text);
  for (const [keyword, curve] of Object.entries({linear: [0, 0, 1, 1], ease: [0.25, 0.1, 0.25, 1], 'ease-in': [0.42, 0, 1, 1], 'ease-out': [0, 0, 0.58, 1], 'ease-in-out': [0.42, 0, 0.58, 1]})) assert.deepEqual(parseCssEasing(` ${keyword} `), curve);
  assert.deepEqual(parseCssEasing('cubic-bezier(0.24, 1, 0.4, 1)'), [0.24, 1, 0.4, 1]);
  for (const text of ['steps(4)', '', 'cubic-bezier(2, 0, 0.5, 1)', 'linear(0, 1)', 'EASE', 'ease, linear']) assert.equal(parseCssEasing(text), null, text);
});

test('theme tempo reads only the owning view and defaults safely without document/style values', () => {
  for (const element of [null, undefined, {}, {ownerDocument: {}}, {ownerDocument: {defaultView: null}}]) assert.equal(themeTempo(element), 1);
  for (const text of ['', ' ', '0', '-1', 'NaN', 'Infinity', '2x']) assert.equal(themeTempo(styled(text).element), 1, text);
  for (const [text, expected] of [[' 2 ', 2], ['.5', 0.5], ['1e-1', 0.1]]) {
    const {element, reads} = styled(text);
    assert.equal(themeTempo(element), expected);
    assert.deepEqual(reads, ['--_astryx-motion-tempo']);
  }
});

test('DEC-15 ignores role CSS properties; non-roles and tempo-one preserve identity', () => {
  const {element, reads} = styled('', {
    '--motion-springs-settle': '0.8s 0.3',
    '--motion-timing-curves-move': 'cubic-bezier(0.4, 0, 0.2, 1)',
    '--motion-timing-state-change-ms': '300ms',
  });
  assert.equal(resolveMotion(element, springs.settle), springs.settle);
  assert.equal(resolveMotion(element, timing.curves.move), timing.curves.move);
  assert.equal(resolveMotion(element, timing, 'stateChangeMs'), timing.stateChangeMs);
  assert.equal(resolveMotion(null, springs.settle), springs.settle);
  assert.equal(resolveMotion(undefined, springs.settle), springs.settle);
  const inline = {response: 0.4, dampingRatio: 0.9};
  assert.equal(resolveMotion(element, inline), inline);
  assert.equal(resolveMotion(element, springs.sheetPresent), springs.sheetPresent);
  assert.equal(resolveMotion(element, timing.press, 'scrollBrakeMs'), timing.press.scrollBrakeMs);
  assert.ok(reads.every(name => name === '--_astryx-motion-tempo'));
  assert.equal(reads.length, 2);
});

test('all spring description forms scale correctly, cache by leaf/tempo and never double-scale', () => {
  const forms = {
    response: {response: 0.4, dampingRatio: 0.9},
    duration: {duration: 0.5, bounce: 0.3},
    mass: {mass: 3, stiffness: 1000, damping: 500},
    implicitMass: {stiffness: 200, damping: 20},
  };
  registerMotionTable('contractForms', forms, {roles: Object.keys(forms)});
  for (const tempo of [0.5, 1, 2, 3]) {
    const {element} = styled(String(tempo));
    for (const [name, leaf] of Object.entries(forms)) {
      const before = {...leaf};
      const resolved = resolveMotion(element, leaf);
      if (tempo === 1) assert.equal(resolved, leaf);
      else {
        assert.notEqual(resolved, leaf);
        const expected = name === 'response' ? {response: 0.4 * tempo, dampingRatio: 0.9}
          : name === 'duration' ? {duration: 0.5 * tempo, bounce: 0.3}
          : {...('mass' in leaf ? {mass: leaf.mass} : {}), stiffness: leaf.stiffness / tempo ** 2, damping: leaf.damping / tempo};
        assert.deepEqual(resolved, expected);
        assert.equal(motionRoleOf(resolved), undefined);
        assert.equal(resolveMotion(element, resolved), resolved);
        assert.equal(resolveMotion(styled('7').element, resolved), resolved);
      }
      assert.equal(resolveMotion(styled(String(tempo)).element, leaf), resolved);
      assert.equal(resolveMotion(element, forms, name), resolved);
      assert.deepEqual(leaf, before);
      close(naturalFrequency(toSpring(resolved)) / naturalFrequency(toSpring(leaf)), 1 / tempo);
      close(dampingRatioOf(toSpring(resolved)), dampingRatioOf(toSpring(leaf)));
    }
  }
  assert.notEqual(resolveMotion(styled('2').element, forms.response), resolveMotion(styled('3').element, forms.response));
  const twin = registerSpringRole('contractForms.twin', {...forms.response});
  assert.notEqual(resolveMotion(styled('2').element, twin), resolveMotion(styled('2').element, forms.response));
});

test('every UIKit spring role resolves by its measured form; curves/fixed roles/non-roles do not read tempo', () => {
  const tracking = {tracking: {response: 0.2, dampingRatio: 0.8}};
  const progress = {reducedMotionPulseMs: 600};
  registerMotionTable('switchControl', tracking, {roles: ['tracking']});
  registerMotionTable('progress', progress, {roles: ['reducedMotionPulseMs']});
  const {element, reads} = styled('2');
  for (const leaf of [springs.fingerTracking, tracking.tracking, timing.curves.move, springs.sheetPresent, springs.keyboard, scroll.bounce]) assert.equal(resolveMotion(element, leaf), leaf);
  assert.equal(resolveMotion(element, progress, 'reducedMotionPulseMs'), 600);
  assert.equal(resolveMotion(element, timing, 'reducedMotionCrossFadeMs'), 200);
  assert.equal(resolveMotion(element, reducedMotionCrossFade, 'durationMs'), 200);
  assert.deepEqual(reads, []);
  for (const name of springNames.filter(name => name !== 'fingerTracking')) {
    const leaf = springs[name];
    const resolved = resolveMotion(element, leaf);
    if ('response' in leaf) assert.deepEqual(resolved, {response: leaf.response * 2, dampingRatio: leaf.dampingRatio});
    else if ('duration' in leaf) assert.deepEqual(resolved, {duration: leaf.duration * 2, bounce: leaf.bounce});
    else assert.deepEqual(resolved, {mass: leaf.mass, stiffness: leaf.stiffness / 4, damping: leaf.damping / 2});
  }
  assert.equal(resolveMotion(element, timing, 'stateChangeMs'), 500);
  assert.equal(timing.press, press);
});

test('settle and move timing use actual spring solver and canonical linear easing', () => {
  const {element} = styled('2');
  const resolved = toSpring(resolveMotion(element, springs.settle));
  assert.equal(resolveSettleMs(element, springs.settle), settlingDuration(resolved) * 1000);
  const move = {from: 300, to: 0, velocity: -90, epsilon: 0.01};
  const curve = solveSpring(resolved, move);
  const ms = curve.settleTime(move.epsilon) * 1000;
  assert.equal(resolveSettleMs(element, springs.settle, move), ms);
  const timingResult = resolveMoveTiming(element, springs.settle, move, 150);
  assert.equal(timingResult.durationMs, ms);
  const stops = timingResult.easing.slice(7, -1).split(', ').map(Number);
  assert.equal(stops.length, sampleCount(ms));
  assert.equal(stops[0], 0);
  assert.equal(stops.at(-1), 1);
  const firstDone = stops.indexOf(1);
  assert.ok(firstDone > 0 && firstDone < stops.length - 1);
  assert.ok(stops.slice(firstDone).every(value => value === 1));
  for (let i = 0; i < firstDone; i++) {
    const t = i / (stops.length - 1) * ms;
    const rounded = Math.round(((curve.value(t / 1000) - 300) / -150) * 10000) / 10000;
    // CSS text serializes negative zero as "0".
    assert.equal(stops[i], rounded === 0 ? 0 : rounded);
  }
  assert.deepEqual(resolveMoveTiming(element, springs.settle, move, move.from), {durationMs: ms, easing: linearEasing(ms, () => 1)});
  const still = {from: 1, to: 1, epsilon: 0.01};
  assert.deepEqual(resolveMoveTiming(null, springs.settle, still), {durationMs: 0, easing: 'linear(1, 1)'});
  assert.equal(sampleCount(0), 2);
  assert.equal(sampleCount(1000), 61);
  assert.equal(linearEasing(0, () => 0.123456), 'linear(0.1235, 0.1235)');
});

test('Rust legacy move curve is exactly canonical, frozen and tempo-independent', () => {
  const legacy = legacyTiming();
  assert.deepEqual(Array.from(legacy.curves.move), [0.42, 0, 0.58, 1]);
  assert.deepEqual(Array.from(legacy.curves.move), timing.curves.move);
  assert.equal(Object.isFrozen(legacy), true);
  assert.equal(Object.isFrozen(legacy.curves), true);
  assert.equal(Object.isFrozen(legacy.curves.move), true);
  assert.equal(reducedMotionCrossFade.curve, timing.curves.move);
  assert.equal(resolveMotion(styled('9').element, timing.curves.move), timing.curves.move);
});

// Rust selects warnings at compile time, not from Node's environment. Keep
// the four host configurations and exercise production with a release probe.
// Keep the warning payload assertions: the Rust warning ABI currently only
// accepts the message. Runtime errors still carry extra arguments.
for (const mode of ['missing', 'empty', 'development', 'production']) {
  const release = process.env.MOTION_CONTRACT_PROBE_RELEASE_JS;
  if (mode === 'production' && !release) {
    test('production diagnostics require a release probe', () => assert.fail('Set MOTION_CONTRACT_PROBE_RELEASE_JS'));
    continue;
  }
  const api = diagnostics(await loadProbe(mode === 'production' ? release : undefined));
  const fresh = diagnostics(await loadProbe(mode === 'production' ? release : undefined));
  test(`Rust dev warnings and runtime errors (${mode})`, () => {
    assert.equal(api.isDebug, mode !== 'production');
    const warnings = [], errors = [], extra = {offending: true};
    const saved = globalThis.process;
    const {warn, error} = console;
    try {
      if (mode === 'missing') delete globalThis.process;
      else globalThis.process = mode === 'empty' ? {} : {env: {NODE_ENV: mode}};
      console.warn = (...args) => warnings.push(args);
      console.error = (...args) => errors.push(args);
      assert.equal(api.formatDevMessage('Widget', 'message'), 'Widget: message');
      api.devWarn('Widget', 'warning', extra);
      api.warnOnce('key', 'Widget', 'once', extra);
      api.warnOnce('key', 'Other', 'ignored');
      api.warnOnce('other', 'Widget', 'second');
      const a = api.createDevWarnings(), b = api.createDevWarnings();
      a('Widget', 'instance'); a('Widget', 'instance');
      a('Widget', 'different text', 'instance');
      b('Widget', 'instance');
      a('Widget', 'distinct key', 'distinct');
      // Reinstantiation is the Rust owner boundary instead of a test-only reset API.
      fresh.warnOnce('key', 'Widget', 'after new instance');
      api.devError('Widget', 'runtime failure', extra);
    } finally {
      globalThis.process = saved;
      console.warn = warn;
      console.error = error;
    }
    assert.deepEqual(errors, [['Widget: runtime failure', extra]]);
    assert.deepEqual(warnings, mode === 'production' ? [] : [
      ['Widget: warning', extra], ['Widget: once', extra], ['Widget: second'],
      ['Widget: instance'], ['Widget: instance'], ['Widget: distinct key'], ['Widget: after new instance'],
    ]);
  });
}

const realmA = sharedRealm(await loadProbe());
const realmB = sharedRealm(await loadProbe());
test('existing Dioxus shared realm: copy/version identity and rejected collision preservation', () => {
  const a = realmA;
  const b = realmB;
  const context = globalThis;
  const name = 'motion-foundation/roles-contract';
  assert.equal(a.sharedKey(name, 1), Symbol.for(`astryx.dioxus.shared/${name}/v1`));
  assert.notEqual(a.sharedKey(name, 1), Symbol.for(`@astryxdesign/core/${name}/v1`));
  assert.equal(a.sharedKey(name, 1), b.sharedKey(name, 1));
  assert.notEqual(a.sharedKey(name, 1), a.sharedKey(name, 2));
  let creates = 0;
  const value = a.sharedState(name, 1, () => { creates++; return {}; });
  assert.equal(b.sharedState(name, 1, () => { throw new Error('duplicate initialization'); }), value);
  assert.equal(creates, 1);
  assert.notEqual(a.sharedState(name, 2, () => ({})), value);
  const key = Symbol.for('astryx.dioxus.shared/roles-contract/collision/v1');
  const collision = {unrelated: true};
  context[key] = collision;
  const fallback = {};
  assert.equal(a.realmValue(key, () => fallback, () => false), fallback);
  assert.equal(context[key], collision);
  assert.equal(b.realmValue(key, () => null, value => value === collision), collision);
  const undefinedKey = Symbol.for('astryx.dioxus.shared/roles-contract/undefined/v1');
  context[undefinedKey] = undefined;
  assert.equal(a.realmValue(undefinedKey, () => { throw new Error('own undefined is present'); }), undefined);
  const object = {};
  const map = a.sharedWeakMap(`${name}/map`, 1);
  map.set(object, value);
  assert.equal(b.sharedWeakMap(`${name}/map`, 1).get(object), value);
  const set = a.sharedWeakSet(`${name}/set`, 1);
  set.add(object);
  assert.equal(b.sharedWeakSet(`${name}/set`, 1).has(object), true);
});

// Foreign-realm structural fixtures deliberately have no browser constructors.
const foreign = runInNewContext(`(() => {
  const doc = {nodeType: 9, parentNode: null};
  const outerHost = {nodeType: 1, namespaceURI: 'http://www.w3.org/1999/xhtml', parentNode: doc, getRootNode: () => doc};
  const outerRoot = {nodeType: 11, host: outerHost, mode: 'open', parentNode: null};
  const innerHost = {nodeType: 1, parentNode: outerRoot, getRootNode: () => outerRoot};
  const innerRoot = {nodeType: 11, host: innerHost, mode: 'closed', parentNode: null};
  const slot = {nodeType: 1, parentNode: innerRoot};
  const lightParent = {nodeType: 1, parentNode: doc};
  const child = {nodeType: 1, parentNode: lightParent, assignedSlot: slot};
  return {doc, outerHost, outerRoot, innerHost, innerRoot, slot, lightParent, child};
})()`);

test('node guards accept structural foreign-realm nodes, not local instanceof assumptions', () => {
  assert.equal(foreign.child instanceof Object, false);
  for (const value of [null, undefined, 1, 'node', {}, {nodeType: '1'}]) assert.equal(nodeType.isNode(value), false);
  assert.equal(nodeType.isNode(foreign.child), true);
  assert.equal(nodeType.isElement(foreign.child), true);
  assert.equal(nodeType.isDocument(foreign.doc), true);
  assert.equal(nodeType.isElement(foreign.doc), false);
  assert.equal(nodeType.isHTMLElement(foreign.outerHost), true);
  assert.equal(nodeType.isHTMLElement({nodeType: 1, namespaceURI: 'http://www.w3.org/2000/svg'}), false);
  assert.equal(nodeType.isShadowRoot(foreign.innerRoot), true);
  assert.equal(nodeType.isShadowRoot({nodeType: 11}), false);
  assert.equal(nodeType.isShadowRoot({nodeType: 1, host: foreign.outerHost}), false);
});

test('flat-tree slot precedence, shadow boundaries, outward roots and deep focus', () => {
  const {doc, outerHost, outerRoot, innerHost, innerRoot, slot, lightParent, child} = foreign;
  assert.equal(parentAcrossShadow(child), slot);
  assert.equal(parentAcrossShadow(slot), innerHost);
  assert.equal(parentAcrossShadow(innerHost), outerHost);
  assert.equal(parentAcrossShadow(doc), null);
  // A root itself has no parentNode: crossing its host is shadowHostOf's job.
  assert.equal(parentAcrossShadow(innerRoot), null);
  assert.equal(shadowHostOf(innerRoot), innerHost);
  assert.equal(shadowHostOf(outerRoot), outerHost);
  assert.equal(shadowHostOf(child), null);
  assert.equal(containsAlongFlatTree(child, child), true);
  assert.equal(containsAlongFlatTree(slot, child), true);
  assert.equal(containsAlongFlatTree(innerHost, child), true);
  assert.equal(containsAlongFlatTree(outerHost, child), true);
  assert.equal(containsAlongFlatTree(doc, child), true);
  assert.equal(containsAlongFlatTree(lightParent, child), false);
  assert.equal(containsAlongFlatTree(outerRoot, child), false);
  assert.deepEqual(shadowRootsOutward(innerRoot), [{root: innerRoot, host: innerHost}, {root: outerRoot, host: outerHost}]);
  assert.deepEqual(shadowRootsOutward(child), []);
  const focused = {nodeType: 1};
  const nested = {nodeType: 1, shadowRoot: {activeElement: focused}};
  const host = {nodeType: 1, shadowRoot: {activeElement: nested}};
  assert.equal(deepActiveElement({activeElement: host}), focused);
  assert.equal(deepActiveElement({activeElement: {shadowRoot: {activeElement: null}}}).shadowRoot.activeElement, null);
  assert.equal(deepActiveElement(null), null);
  assert.equal(deepActiveElement(undefined), null);
  assert.equal(deepActiveElement({activeElement: null}), null);
});

test('dialog display/popover guards use only their documented DOM boundary', () => {
  const dialog = (open, popover, boxes) => ({open, matches(selector) { assert.equal(selector, ':popover-open'); return popover; }, getClientRects: () => Array(boxes).fill({})});
  assert.equal(nodeType.isShownAsPopover({matches() { throw new SyntaxError('unsupported pseudo-class'); }}), false);
  assert.equal(nodeType.isDialogShown(dialog(true, false, 1)), true);
  assert.equal(nodeType.isDialogShown(dialog(false, true, 1)), true);
  assert.equal(nodeType.isDisplayedWhileClosed(dialog(false, false, 1)), true);
  assert.equal(nodeType.isDisplayedWhileClosed(dialog(false, false, 0)), false);
  assert.equal(nodeType.isDisplayedWhileClosed(dialog(false, true, 1)), false);
  assert.equal(nodeType.isDisplayedWhileClosed(dialog(true, false, 1)), false);
});

// This fixture mocks attribute/closest boundaries; it does not execute native DOM APIs.
class AttributeBoundary {
  constructor(parent = null) { this.parentElement = parent; this.attributes = new Map(); }
  setAttribute(name, value) { this.attributes.set(name, value); }
  removeAttribute(name) { this.attributes.delete(name); }
  closest(selector) {
    assert.equal(selector, '[data-astryx-reduced-motion]');
    for (let at = this; at != null; at = at.parentElement) {
      if (at.attributes.has('data-astryx-reduced-motion')) return at;
    }
    return null;
  }
}

test('reduction mark props, root propagation, unmarking and nearest-element lookup', () => {
  assert.deepEqual(reducedMotionMarkProps(true), {'data-astryx-reduced-motion': ''});
  assert.deepEqual(reducedMotionMarkProps(false), {});
  const html = new AttributeBoundary();
  const theme = new AttributeBoundary(html);
  const child = new AttributeBoundary(theme);
  const portal = new AttributeBoundary(html);
  assert.equal(themeReducesMotion(child), false);
  setRootReducedMotionMark(html, true);
  assert.deepEqual([...html.attributes], [['data-astryx-reduced-motion', '']]);
  assert.equal(themeReducesMotion(html), true);
  assert.equal(themeReducesMotion(child), true);
  assert.equal(themeReducesMotion(portal), true);
  setRootReducedMotionMark(html, false);
  assert.equal(html.attributes.size, 0);
  theme.setAttribute('data-astryx-reduced-motion', '');
  assert.equal(themeReducesMotion(child), true);
  assert.equal(themeReducesMotion(portal), false);
  // The original reads presence, not an attribute string's boolean interpretation.
  theme.setAttribute('data-astryx-reduced-motion', 'false');
  assert.equal(themeReducesMotion(child), true);
  setRootReducedMotionMark(theme, false);
  assert.equal(themeReducesMotion(child), false);
  for (const value of [null, undefined, {}]) assert.equal(themeReducesMotion(value), false);
});

if (failures.length) throw new AggregateError(failures, `${failures.length} of ${cases} roles-contract cases failed`);
console.log(`roles-contract: ${cases} cases passed; structural fixtures only, no browser/compositor claim`);
