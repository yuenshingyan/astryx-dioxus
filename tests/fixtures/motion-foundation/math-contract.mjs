// Contract vectors and tolerances from Meta Astryx 476a3153417dbf75c565f7df05b0784e94ddd59e,
// packages/core/src/motion/{spring,bezier,decay,coast,reducedMotionPlan,animator}.test.ts.
// Run from the project root: node tests/fixtures/motion-foundation/math-contract.mjs
// No DOM/compositor emulation: animator checks use the real engine without an element.
import assert from 'node:assert/strict';
import {
  absoluteVelocity, dampingRatioOf, durationBounceOf, naturalFrequency,
  relativeVelocity, responseDampingOf, responseOf, SETTLING_EPSILON,
  settlingDuration, solveSpring, solveSpringTowardRamp, springFromDurationBounce,
  springFromPhysics, springFromResponse, springFromUIKitDampingDuration, toSpring,
} from '../../../src/motion/spring.js';
import {cubicBezier} from '../../../src/motion/bezier.js';
import {decayRestDistance, solveDecay} from '../../../src/motion/decay.js';
import {coast} from '../../../src/motion/coast.js';
import {planReducedMotion, TRAVEL_PROPERTIES} from '../../../src/motion/reduced_motion_plan.js';
import {createMotionEngine, SETTLE_THRESHOLD} from '../../../src/motion/animator.js';

let assertions = 0;
const ok = (condition, message) => { assertions++; assert.ok(condition, message); };
const equal = (actual, expected) => { assertions++; assert.deepStrictEqual(actual, expected); };
// Same absolute tolerance as Vitest toBeCloseTo(digits), not a relative tolerance.
function close(actual, expected, digits, label = '') {
  ok(Number.isFinite(actual) && Math.abs(actual - expected) < 0.5 * 10 ** -digits,
    `${label}: ${actual} != ${expected} (${digits} digits)`);
}
function rejects(call) { assertions++; assert.throws(call, RangeError); }

// Independent RK4 integration of the ODE, including a time-dependent ramp target.
// This is a numerical reference only; no candidate solver is used to build it.
function integrate(spring, release, slope = 0, until = 1.5) {
  const {mass, stiffness, damping} = spring;
  const target = release.to ?? release.target;
  const acceleration = (t, x, v) =>
    (-stiffness * (x - target - slope * t) - damping * v) / mass;
  const dt = 1e-4;
  let x = release.from;
  let v = release.velocity;
  const samples = [{t: 0, value: x, velocity: v}];
  for (let i = 1; i <= Math.round(until / dt); i++) {
    const t = (i - 1) * dt;
    const a = v, av = acceleration(t, x, v);
    const b = v + dt / 2 * av;
    const bv = acceleration(t + dt / 2, x + dt / 2 * a, b);
    const c = v + dt / 2 * bv;
    const cv = acceleration(t + dt / 2, x + dt / 2 * b, c);
    const d = v + dt * cv;
    const dv = acceleration(t + dt, x + dt * c, d);
    x += dt / 6 * (a + 2 * b + 2 * c + d);
    v += dt / 6 * (av + 2 * bv + 2 * cv + dv);
    if (i % 100 === 0) samples.push({t: i * dt, value: x, velocity: v});
  }
  return samples;
}

const ratios = [0, 0.05, 0.3, 0.5, 0.75, 0.9, 0.99, 0.999999, 1, 1.000001, 1.2, 2, 5];
const responses = [0.15, 0.35, 0.5, 1];
const releases = [
  {from: 0, to: 1, velocity: 0}, {from: 0, to: 300, velocity: 0},
  {from: 300, to: 0, velocity: -2500}, {from: -120, to: 80, velocity: 4000},
  {from: 50, to: 50, velocity: 1800},
];
for (const dampingRatio of ratios) {
  for (const response of responses) {
    const spring = springFromResponse({response, dampingRatio});
    for (const release of releases) {
      const curve = solveSpring(spring, release);
      const scale = Math.max(1, Math.abs(release.from - release.to), Math.abs(release.velocity) * response);
      for (const sample of integrate(spring, release)) {
        ok(Math.abs(curve.value(sample.t) - sample.value) < 1e-6 * scale,
          `RK4 position: ratio=${dampingRatio}, response=${response}, t=${sample.t}`);
        ok(Math.abs(curve.velocity(sample.t) - sample.velocity) < 1e-6 * scale * 2 * Math.PI / response,
          `RK4 velocity: ratio=${dampingRatio}, response=${response}, t=${sample.t}`);
      }
      if (dampingRatio > 0) {
        for (const threshold of [1, 0.1, 0.001]) {
          const settle = curve.settleTime(threshold);
          ok(Number.isFinite(settle), 'damped spring settles');
          for (let i = 0; i <= 400; i++) {
            ok(Math.abs(curve.value(settle + i / 400 * 3 * response) - release.to) <= threshold * (1 + 1e-9),
              'settling envelope bounds every later sample');
          }
        }
      }
    }
  }
  const initial = solveSpring(springFromResponse({response: 0.4, dampingRatio}),
    {from: 10, to: 250, velocity: -700});
  close(initial.value(0), 10, 9);
  close(initial.velocity(0), -700, 6);
}
for (const dampingRatio of [1 - 1e-5, 1 - 1e-7, 1 + 1e-7, 1 + 1e-5]) {
  const release = {from: 0, to: 300, velocity: 1200};
  const critical = solveSpring(springFromResponse({response: 0.5, dampingRatio: 1}), release);
  const near = solveSpring(springFromResponse({response: 0.5, dampingRatio}), release);
  for (let t = 0; t <= 1.5; t += 0.01) ok(Math.abs(near.value(t) - critical.value(t)) < 0.01);
}
const undamped = solveSpring(springFromDurationBounce({duration: 0.5, bounce: 1}), {from: 0, to: 1});
for (let t = 0; t <= 2; t += 0.05) close(undamped.value(t), 1 - Math.cos(2 * Math.PI * t / 0.5), 9);
equal(undamped.settleTime(0.001), Infinity);
equal(solveSpring(undamped.spring, {from: 5, to: 5}).settleTime(0.001), 0);
const resting = solveSpring(springFromResponse({response: 0.4, dampingRatio: 0.8}), {from: 5, to: 5});
equal(resting.settleTime(0.5), 0);
for (const threshold of [0, -1, NaN]) equal(resting.settleTime(threshold), Infinity);

for (const [spring, slope] of [
  [springFromResponse({response: 0.32, dampingRatio: 0.8}), 0.16],
  [springFromResponse({response: 0.3, dampingRatio: 1}), -40],
  [springFromPhysics({stiffness: 100, damping: 40, allowOverdamping: true}), 250],
]) {
  const release = {from: 1, velocity: 0.5, target: 1.02, slope};
  const curve = solveSpringTowardRamp(spring, release);
  for (const sample of integrate(spring, release, slope)) {
    ok(Math.abs(curve.value(sample.t) - sample.value) < 1e-7 * Math.max(1, Math.abs(slope)));
    ok(Math.abs(curve.velocity(sample.t) - sample.velocity) < 1e-6 * Math.max(1, Math.abs(slope)));
  }
}
const rampSpring = springFromResponse({response: 0.3, dampingRatio: 1});
const ramp = solveSpringTowardRamp(rampSpring, {from: 0, velocity: 2, target: 0, slope: 10});
close(ramp.value(0), 0, 12); close(ramp.velocity(0), 2, 12);
close(ramp.lag, rampSpring.damping * 10 / rampSpring.stiffness, 12);
close(ramp.value(5), 50 - ramp.lag, 6); close(ramp.velocity(5), 10, 6);

for (const duration of [0.15, 0.3, 0.5, 0.75, 1.2]) {
  for (const bounce of [-0.9, -0.5, -0.1, 0, 0.15, 0.3, 0.6, 0.95, 1]) {
    const spring = springFromDurationBounce({duration, bounce});
    close(spring.stiffness, (2 * Math.PI / duration) ** 2, 9);
    close(spring.damping, bounce >= 0 ? (1 - bounce) * 4 * Math.PI / duration : 4 * Math.PI / (duration * (1 + bounce)), 9);
    close(durationBounceOf(spring).duration, duration, 9);
    close(durationBounceOf(spring).bounce, bounce, 9);
    equal(toSpring({duration, bounce}), spring);
  }
}
for (const [response, dampingRatio, stiffness, damping, settling] of [
  [0.3, 0.75, 438.64908449286042, 31.415926535897931, 0.4880138408543766],
  [0.35, 0.87, 322.27279677026473, 31.2364069556928, 0.5073965509413827],
]) {
  const spring = springFromResponse({response, dampingRatio});
  close(spring.stiffness, stiffness, 9); close(spring.damping, damping, 9);
  close(settlingDuration(spring), settling, 9);
  equal(toSpring({response, dampingRatio}), spring);
}
const physics = springFromPhysics({mass: 2, stiffness: 300, damping: 20});
close(naturalFrequency(physics), Math.sqrt(150), 12);
close(responseDampingOf(physics).response, 2 * Math.PI / Math.sqrt(150), 12);
close(responseDampingOf(physics).dampingRatio, 20 / (2 * Math.sqrt(600)), 12);
close(responseOf(physics), responseDampingOf(physics).response, 12);
equal(toSpring({mass: 2, stiffness: 300, damping: 20}), physics);
equal(springFromPhysics({stiffness: 100, damping: 50}).damping, 20);
close(dampingRatioOf(springFromPhysics({stiffness: 100, damping: 50, allowOverdamping: true})), 2.5, 12);
equal(springFromDurationBounce({duration: 0.5, bounce: 2}).damping, 0);
for (const bad of [0, -1, NaN, Infinity, -Infinity]) {
  rejects(() => springFromDurationBounce({duration: bad, bounce: 0}));
  rejects(() => springFromResponse({response: bad, dampingRatio: 1}));
  rejects(() => springFromPhysics({mass: bad, stiffness: 100, damping: 1}));
  rejects(() => springFromPhysics({stiffness: bad, damping: 1}));
  rejects(() => springFromUIKitDampingDuration({duration: bad, dampingRatio: 1}));
}
for (const bad of [NaN, Infinity, -Infinity]) rejects(() => springFromDurationBounce({duration: 1, bounce: bad}));
for (const bad of [-1, NaN, Infinity, -Infinity]) {
  rejects(() => springFromResponse({response: 1, dampingRatio: bad}));
  rejects(() => springFromPhysics({stiffness: 100, damping: bad}));
}
equal(relativeVelocity(100, 0, 200), 0.5); equal(absoluteVelocity(0.5, 0, 200), 100);
equal(relativeVelocity(-100, 300, 100), 0.5); equal(relativeVelocity(1, 5, 5), Infinity);
equal(SETTLING_EPSILON, 0.001);
const caSettling = [
  [5, 0, 2.854974609888761], [5, 5, 2.854974609888761], [5, -5, 2.992531378997136],
  [10, 0, 1.4727003346780927], [10, 5, 1.3815510557964277], [10, -5, 1.5350814063145797],
  [15, 0, 1.0220937981854987], [15, 5, 0.9637816892907282], [15, -5, 1.0625267085113923],
];
for (const [damping, initialVelocity, expected] of caSettling) {
  close(settlingDuration(springFromPhysics({stiffness: 100, damping}), {initialVelocity}), expected, 12);
}
for (const [duration, bounce, initialVelocity, expected] of [
  [0.3, 0, 0, 0.4409405178437803], [0.3, 0, 2, 0.43617534275714415],
  [0.3, 0.15, 0, 0.4419904194536484], [0.3, 0.15, 2, 0.4379526271453696],
  [0.3, 0.3, 0, 0.5177731699046524], [0.5, 0, 0, 0.734900863],
  [0.5, 0.15, 0, 0.736650699089414], [0.5, 0.3, 2, 0.8493819071116907],
  [1, 0, 0, 1.469801726], [1, 0, 2, 1.410252226],
  [1, 0.15, 2, 1.4240715395795775], [1, 0.3, 0, 1.725910566348841],
]) {
  const actual = settlingDuration(springFromDurationBounce({duration, bounce}), {initialVelocity});
  if (bounce > 0) close(actual, expected, 12);
  else ok(Math.abs(actual - expected) / expected < 3e-4, 'upstream critical UIKit tolerance');
}
for (const [duration, dampingRatio, stiffness, damping] of [
  [0.3, 0.5, 1796.883, 42.3897], [0.3, 0.8, 898.86, 47.9696], [0.3, 1, 947.288, 61.5561],
  [0.5, 0.5, 646.878, 25.4338], [0.5, 0.8, 323.589, 28.7817], [0.5, 1, 341.024, 36.9337],
  [1, 0.5, 161.72, 12.7169], [1, 0.8, 80.897, 14.3909], [1, 1, 85.256, 18.4668],
]) {
  const spring = springFromUIKitDampingDuration({duration, dampingRatio});
  equal(spring.mass, 1);
  ok(Math.abs(spring.stiffness - stiffness) / stiffness < 1e-4);
  ok(Math.abs(spring.damping - damping) / damping < 1e-4);
}
close(settlingDuration(springFromUIKitDampingDuration({duration: 0.4, dampingRatio: 1})), 0.4, 3);
close(Math.sqrt(springFromUIKitDampingDuration({duration: 1, dampingRatio: 0.625}).stiffness), (11.0335 + 10.3869) / 2, 9);

const bezierPoints = [[0.25, 0.1, 0.25, 1], [0.42, 0, 0.58, 1], [0.42, 0, 1, 1],
  [0, 0, 0.58, 1], [0.24, 1, 0.4, 1], [0.3, 0, 0.6, 0.6]];
const axis = (a, b, t) => 3 * a * t * (1 - t) ** 2 + 3 * b * t * t * (1 - t) + t ** 3;
for (const points of bezierPoints) {
  const ease = cubicBezier(points);
  for (let i = 0; i <= 256; i++) {
    const t = i / 256;
    close(ease(axis(points[0], points[2], t)), axis(points[1], points[3], t), 5);
  }
  equal([ease(-0.5), ease(0), ease(1), ease(1.5)], [0, 0, 1, 1]);
}
const easeMove = cubicBezier([0.42, 0, 0.58, 1]);
close(easeMove(0.5), 0.5, 9);
for (let x = 0; x <= 0.5; x += 0.05) close(easeMove(x) + easeMove(1 - x), 1, 6);

// Independent literal per-millisecond simulation of UIScrollView deceleration.
function perMillisecond(from, velocity, rate, ms) {
  let value = from, speed = velocity / 1000;
  for (let i = 0; i < ms; i++) {
    value += speed * (1 - rate) / -Math.log(rate);
    speed *= rate;
  }
  return {value, velocity: speed * 1000};
}
for (const rate of [0.998, 0.99]) {
  for (const velocity of [-3000, -400, 150, 2500, 8000]) {
    const curve = solveDecay({from: 100, velocity, rate});
    for (const ms of [0, 1, 16, 100, 250, 600, 1500, 4000]) {
      const expected = perMillisecond(100, velocity, rate, ms);
      close(curve.value(ms / 1000), expected.value, 6);
      close(curve.velocity(ms / 1000), expected.velocity, 6);
    }
  }
}
const decay = solveDecay({from: 0, velocity: 2000});
close(decay.rest, 2000 / (-1000 * Math.log(0.998)), 9);
close(decay.value(60), decay.rest, 6); close(decayRestDistance(2000), decay.rest, 9);
close(decay.rest / (2000 / 1000 * 0.998 / (1 - 0.998)), 499.5 / 499, 3);
const fast = solveDecay({from: 0, velocity: 2000, rate: 0.99});
ok(fast.rest < decay.rest); ok(fast.settleTime(0.5) < decay.settleTime(0.5));
for (const velocity of [-5000, 5000]) {
  const curve = solveDecay({from: 0, velocity});
  for (const threshold of [5, 0.5, 0.01]) {
    const t = curve.settleTime(threshold);
    close(Math.abs(curve.value(t) - curve.rest), threshold, 9);
    ok(Math.abs(curve.value(t + 0.5) - curve.rest) < threshold);
  }
  close(Math.abs(curve.velocity(curve.timeToSpeed(100))), 100, 9);
  equal(curve.timeToSpeed(6000), 0); equal(curve.timeToSpeed(0), Infinity);
  const target = Math.sign(velocity) * 400;
  ok(curve.timeToReach(target) !== null);
  close(curve.value(curve.timeToReach(target)), target, 9);
  equal(curve.timeToReach(-target), null);
  equal(curve.timeToReach(curve.rest), null);
  equal(curve.timeToReach(curve.rest + Math.sign(velocity)), null);
  for (const threshold of [0, -1, NaN]) equal(curve.settleTime(threshold), Infinity);
}
const still = solveDecay({from: 3, velocity: 0});
equal(still.value(100), 3); equal(still.velocity(100), 0); equal(still.settleTime(0.5), 0);
equal(still.timeToReach(3), 0); equal(still.timeToReach(4), null);
equal(solveDecay({from: 0, velocity: 0.1}).settleTime(0.5), 0);
for (const rate of [-1, 0, 1, 2, NaN, Infinity, -Infinity]) {
  rejects(() => solveDecay({from: 0, velocity: 1, rate}));
  rejects(() => decayRestDistance(1, rate));
}

// The real engine supplies presentation state to coast(), never an engine substitute.
let clock = 0;
const frameQueue = [];
const engines = [];
function engine(initial = {}) {
  const animator = createMotionEngine(null, {initial, now: () => clock,
    requestFrame: callback => frameQueue.push(callback)});
  engines.push(animator);
  return animator;
}
try {
  const a = engine();
  equal(a.element, null); equal(a.reducedMotion(), 'off');
  equal(['x', 'y', 'rotate', 'scaleX', 'scaleY', 'opacity'].map(p => a.get(p)), [0, 0, 0, 1, 1, 1]);
  equal(['x', 'y', 'rotate', 'scaleX', 'scaleY', 'opacity'].map(p => a.getVelocity(p)), [0, 0, 0, 0, 0, 0]);
  a.set({x: NaN, y: Infinity, rotate: -Infinity, opacity: 0.5, scale: 2, scaleX: 3, unknown: 9});
  equal([a.get('x'), a.get('y'), a.get('rotate'), a.get('opacity'), a.get('scale'), a.get('scaleY')], [0, 0, 0, 0.5, 3, 2]);
  const transition = {spring: {duration: 0.5, bounce: 0}};
  const first = a.animate({x: 100}, transition, {at: 0});
  a.animate({y: 200}, transition, {at: 0});
  const scale = a.animate({scale: 0.5}, transition, {at: 0});
  equal(await first.started, 0);
  clock = 100;
  close(a.get('x'), 35.77395564695645, 12);
  close(a.getVelocity('x'), 449.4373762402091, 12);
  close(first.value('x'), 35.77395564695645, 12);
  close(first.velocity('x'), 449.4373762402091, 12);
  const ownCurve = first.curve('x');
  ok(ownCurve !== null); close(ownCurve.at(0.1), 35.77395564695645, 12);
  equal(ownCurve.at(ownCurve.duration), 100); equal(ownCurve.velocity(ownCurve.duration), 0);
  const next = a.animate({x: -100}, transition, {at: 100});
  close(a.get('x'), 35.77395564695645, 9);
  close(a.getVelocity('x'), 449.4373762402091, 6);
  equal(await first.finished, false);
  // An obsolete handle cannot stop properties now owned by the takeover.
  first.stop();
  close(a.getVelocity('x'), 449.4373762402091, 6);
  clock = 200;
  // Critical response at 200 ms, independently evaluated from (1 + wt)e^-wt.
  const progress = 1 - (1 + 4 * Math.PI * 0.2) * Math.exp(-4 * Math.PI * 0.2);
  close(a.get('y'), 200 * progress, 9);
  close(a.get('scaleX'), 3 + (0.5 - 3) * progress, 9);
  close(a.get('scaleY'), 2 + (0.5 - 2) * progress, 9);
  const frozen = a.get('x');
  a.stop(['x']); equal(await next.finished, false);
  clock = 300;
  equal(a.get('x'), frozen); equal(a.getVelocity('x'), 0);
  ok(a.getVelocity('scaleX') !== 0, 'stopping translate leaves scale running');
  a.set({y: 12}); equal(a.get('y'), 12); equal(a.getVelocity('y'), 0);
  scale.stop(); equal(await scale.finished, false);
  const handed = a.animate({y: 0}, {...transition, velocity: {y: 1500}}, {at: 300});
  equal(a.get('y'), 12); close(a.getVelocity('y'), 1500, 6);
  handed.stop(); equal(await handed.finished, false);
  for (const duration of [-1, NaN, Infinity, -Infinity]) {
    rejects(() => a.play({x: {duration, at: () => 0, velocity: () => 0}}, {at: clock}));
  }
  const empty = a.animate({x: NaN, y: Infinity}, transition, {at: clock});
  equal(empty.properties, []); equal(await empty.finished, true);

  clock = 0;
  const glideEngine = engine({y: 40});
  const glide = coast(glideEngine, {y: -2400}, {at: 0}).y;
  for (const t of [0, 0.016, 0.1, 0.4, 1.2]) {
    const expected = perMillisecond(40, -2400, 0.998, Math.round(t * 1000));
    close(glide.at(t), expected.value, 9); close(glide.velocity(t), expected.velocity, 9);
  }
  equal(glide.isTransition, undefined);
  close(glide.at(glide.duration), 40 - 2400 / (-1000 * Math.log(0.998)), 9);
  equal(glide.velocity(glide.duration), 0);
  const edgeEngine = engine({y: -100});
  const edge = coast(edgeEngine, {y: 3000}, {at: 0, bounds: {y: {min: -2000, max: 0}}}).y;
  const lambda = -1000 * Math.log(0.998);
  const hit = -Math.log1p(-100 * lambda / 3000) / lambda;
  close(edge.at(hit), 0, 6);
  close(edge.velocity(hit - 1e-9), edge.velocity(hit + 1e-9), 2);
  close(edge.velocity(hit), 3000 - 100 * lambda, 9);
  ok(edge.at(hit + 0.06) > 0); equal(edge.at(edge.duration), 0);
  equal(edge.velocity(edge.duration + 1), 0); equal(edge.isTransition, undefined);
  for (const [from, velocity, min, max, end] of [[60, 400, -500, 0, 0], [-60, -400, 0, 500, 0]]) {
    const past = coast(engine({x: from}), {x: velocity}, {at: 0, bounds: {x: {min, max}}}).x;
    equal(past.isTransition, true); close(past.at(0), from, 9); close(past.velocity(0), velocity, 6);
    // Independent critical solution with scroll's pinned duration 0.5, bounce 0.
    const w = 4 * Math.PI;
    close(past.at(0.1), (from + (velocity + w * from) * 0.1) * Math.exp(-w * 0.1), 9);
    equal(past.at(past.duration), end); equal(past.velocity(past.duration), 0);
  }
  for (const from of [-100, -30, 0]) {
    const zero = coast(engine({x: from}), {x: 0}, {at: 0, bounds: {x: {min: -100, max: 0}}}).x;
    equal(zero.duration, 0); equal(zero.at(0), from); equal(zero.velocity(0), 0);
    equal(zero.isTransition, undefined);
  }
  const axes = coast(engine(), {x: 500, y: 200, rotate: 9, scale: 2}, {at: 0});
  equal(Object.keys(axes), ['x', 'y']); close(axes.x.velocity(0), 500, 9); close(axes.y.velocity(0), 200, 9);
  equal(Object.keys(coast(engine(), {x: NaN, y: Infinity}, {at: 0})), []);
  const fastCoast = coast(engine(), {x: 1000}, {at: 0, rate: 0.99}).x;
  close(fastCoast.at(fastCoast.duration), 1000 / (-1000 * Math.log(0.99)), 9);
  const moving = engine();
  moving.animate({x: 100}, transition, {at: 0});
  const fromPresentation = coast(moving, {x: 500}, {at: 100}).x;
  close(fromPresentation.at(0), 35.77395564695645, 12);
  close(fromPresentation.velocity(0), 500, 9);
  equal(SETTLE_THRESHOLD.x, 0.05);
} finally {
  for (const animator of engines) animator.dispose();
  frameQueue.length = 0;
}

function view(overrides = {}) {
  return {valueAt: property => property === 'opacity' ? 1 : 0,
    opacityHeading: () => 1, ownOpacity: () => 1, writesOwnOpacity: () => false,
    borrowedOpacity: null, hasOpacityCurve: false, restingOpacity: 1,
    hasPendingLanding: false, hasWaitingDip: false, ...overrides};
}
const plan = (state, targets, fade = true, role) =>
  planReducedMotion(state, 0, targets, Object.keys(targets), fade, role);
equal(TRAVEL_PROPERTIES, ['x', 'y', 'rotate', 'scaleX', 'scaleY']);
equal(plan(view(), {x: 100, opacity: 0}, false),
  {atOnce: ['x', 'opacity'], opacityFade: null, holds: {}, landing: null});
const entrance = plan(view({valueAt: () => 0}), {x: 100, opacity: 1});
equal(entrance.atOnce, ['x']); equal(entrance.opacityFade, [{at: 0, value: 0}, {at: 200, value: 1}]);
equal(entrance.landing, null);
const exit = plan(view(), {x: 100, opacity: 0});
equal(exit.opacityFade, [{at: 0, value: 1}, {at: 200, value: 0}]);
equal(exit.holds, {x: 0}); equal(exit.landing.at, 200);
equal([...exit.landing.values], [['x', 100]]); equal(exit.landing.fadeIn, null);
for (const [opacityNow, opacityTo] of [[0.5, 1], [1, 0.5]]) {
  const dip = plan(view({valueAt: p => p === 'opacity' ? opacityNow : 0}), {x: 100, opacity: opacityTo});
  equal(dip.opacityFade, [{at: 0, value: opacityNow}, {at: 100, value: 0}]);
  equal(dip.holds, {x: 0}); equal(dip.landing.at, 100);
  equal(dip.landing.fadeIn, {to: opacityTo, ms: 100, isBorrowed: false});
}
const borrowed = plan(view({ownOpacity: () => 0.6}), {x: 100});
equal(borrowed.borrowed, 0.6);
equal(borrowed.opacityFade, [{at: 0, value: 0.6}, {at: 100, value: 0}]);
equal(borrowed.landing.at, 100); equal([...borrowed.landing.values], [['x', 100]]);
equal(borrowed.landing.fadeIn, {to: 0.6, ms: 100, isBorrowed: true});
const hidden = plan(view({ownOpacity: () => 0}), {x: 100});
equal(hidden, {atOnce: ['x'], opacityFade: null, holds: {}, landing: null});
const owned = plan(view({ownOpacity: () => 0, writesOwnOpacity: () => true}), {x: 100});
equal(owned.borrowed, null); equal(owned.landing.fadeIn, {to: 1, ms: 100, isBorrowed: false});
const overlap = plan(view({borrowedOpacity: 0.6, hasOpacityCurve: true,
  valueAt: p => p === 'opacity' ? 0.2 : 0, ownOpacity: () => 0.9}), {x: 100});
equal(overlap.borrowed, 0.6);
equal(overlap.opacityFade, [{at: 0, value: 0.2}, {at: 100, value: 0}]);
equal(overlap.landing.fadeIn, {to: 0.6, ms: 100, isBorrowed: true});
const byRole = plan(view({ownOpacity: () => 0.6}), {y: 40}, true, 'exit');
equal(byRole.opacityFade, [{at: 0, value: 0.6}, {at: 200, value: 0}]);
equal(byRole.landing.restore, 0.6); equal(byRole.landing.restoreIsBorrowed, true);
const roleEntrance = plan(view({ownOpacity: () => 0.6}), {y: 40}, true, 'entrance');
equal(roleEntrance.borrowed, 0.6); equal(roleEntrance.landing, null);
equal(roleEntrance.opacityFade, [{at: 0, value: 0}, {at: 200, value: 0.6}]);
const waiting = view({hasPendingLanding: true, hasWaitingDip: true});
equal(plan(waiting, {opacity: 1}),
  {atOnce: [], opacityFade: null, holds: {}, landing: null, joins: true});
equal(plan(waiting, {opacity: 1, x: 0}).joins, undefined);
equal(plan(waiting, {opacity: 0.5}).joins, undefined);
const pendingEntrance = plan(view({hasPendingLanding: true, valueAt: () => 0}), {opacity: 1});
equal(pendingEntrance.landing.at, 100);
equal(pendingEntrance.landing.fadeIn, {to: 1, ms: 100, isBorrowed: false});
equal(plan(view(), {x: 0}).opacityFade, null);
equal(plan(view(), {opacity: 1}).atOnce, ['opacity']);
console.log(`math-contract: ${assertions} assertions passed (RK4, golden vectors, decay/coast, SSR engine, reduction policy)`);
