import {probe} from './loader.mjs';

const physics = ({mass, stiffness, damping}) => [mass, stiffness, damping];
const method = (receiver, name) => receiver[name].bind(receiver);

export const SETTLING_EPSILON = probe.settling_epsilon();
export const springFromResponse = probe.normalize_spring;
export const springFromDurationBounce = probe.normalize_spring;
export const springFromPhysics = probe.normalize_spring;
export const toSpring = probe.normalize_spring;
export const springFromUIKitDampingDuration = ({duration, dampingRatio}) => probe.uikit_spring(duration, dampingRatio);
export const naturalFrequency = spring => probe.natural_frequency(...physics(spring));
export const dampingRatioOf = spring => probe.damping_ratio(...physics(spring));
export const responseOf = spring => probe.response(...physics(spring));
export const responseDampingOf = spring => probe.response_damping(...physics(spring));
export const durationBounceOf = spring => probe.duration_bounce(...physics(spring));
export const settlingDuration = (spring, {initialVelocity = 0, epsilon = SETTLING_EPSILON} = {}) =>
  probe.settling_duration(...physics(spring), initialVelocity, epsilon);
export const relativeVelocity = probe.relative_velocity;
export const absoluteVelocity = probe.absolute_velocity;

export function solveSpring(spring, {from, to, velocity = 0}) {
  const curve = new probe.ProbeSpring(...physics(spring), from, to, velocity);
  return {spring, value: method(curve, 'value'), velocity: method(curve, 'velocity'), settleTime: method(curve, 'settle_time')};
}

export function solveSpringTowardRamp(spring, {from, target, slope, velocity = 0}) {
  const curve = new probe.ProbeRamp(...physics(spring), from, target, slope, velocity);
  return {lag: curve.lag(), value: method(curve, 'value'), velocity: method(curve, 'velocity')};
}

export const cubicBezier = points => progress => probe.bezier_sample(...points, progress);
export const decayRestDistance = probe.decay_rest_distance;

export function solveDecay({from, velocity, rate}) {
  const curve = new probe.ProbeDecay(from, velocity, rate);
  return {
    rest: curve.rest(), value: method(curve, 'value'), velocity: method(curve, 'velocity'),
    settleTime: method(curve, 'settle_time'), timeToSpeed: method(curve, 'time_to_speed'),
    timeToReach: target => curve.time_to_reach(target) ?? null,
  };
}

export const SETTLE_THRESHOLD = {x: probe.threshold('x')};
export const TRAVEL_PROPERTIES = probe.travel_properties();

export class HeadlessEngine {
  #engine;

  constructor(initial, now) { this.#engine = new probe.ProbeEngine(initial, now); }
  get element() { return this.#engine.element(); }
  reducedMotion() { return this.#engine.reduced_motion(); }
  get(property) { return this.#engine.read(property, false); }
  getVelocity(property) { return this.#engine.read(property, true); }
  set(values) { this.#engine.set(values); }
  play(curves, {at}) { this.#engine.play(curves, at); }
  stop(properties) { this.#engine.stop(properties); }
  dispose() { this.#engine.dispose(); this.#engine.free(); }

  animate(values, transition, {at}) {
    const started = Promise.withResolvers();
    const finished = Promise.withResolvers();
    const call = this.#engine.animate(values, transition, at, started.resolve, (done, error) => {
      if (error !== undefined) finished.reject(error);
      else finished.resolve(done);
    });
    return {
      properties: call.properties(), started: started.promise, finished: finished.promise,
      stop: method(call, 'stop'), value: this.get.bind(this), velocity: this.getVelocity.bind(this),
      curve: key => {
        const curve = call.curve(key);
        return curve ? {duration: curve.duration(), at: method(curve, 'at'), velocity: method(curve, 'velocity')} : null;
      },
    };
  }

  coast(velocity, options) {
    const [x, y] = this.#engine.coast(velocity, options);
    return Object.fromEntries([['x', x], ['y', y]].filter(([, curve]) => curve !== undefined).map(([key, curve]) => [key, {
      duration: curve.duration(), at: method(curve, 'at'), velocity: method(curve, 'velocity'),
      isTransition: curve.is_transition() || undefined,
    }]));
  }
}

export function planReducedMotion(view, at, targets, fade, role) {
  const input = Object.fromEntries(['x', 'y', 'rotate', 'scaleX', 'scaleY', 'opacity'].map(key => [key, view.valueAt(key)]));
  return probe.reduced_plan({
    ...input, opacityHeading: view.opacityHeading(), ownOpacity: view.ownOpacity(), writesOwnOpacity: view.writesOwnOpacity(),
    borrowedOpacity: view.borrowedOpacity, hasOpacityCurve: view.hasOpacityCurve, restingOpacity: view.restingOpacity,
    hasPendingLanding: view.hasPendingLanding, hasWaitingDip: view.hasWaitingDip,
  }, at, targets, fade, role);
}
