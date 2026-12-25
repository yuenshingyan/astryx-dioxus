import {probe} from './loader.mjs';

export function createAnimator() {
  return new probe.ProbeAnimator();
}

export function createAttachableAnimator() {
  const owner = createAnimator();
  return {
    animator: {
      animate: (target, {velocity} = {}) => owner.animate(target, velocity),
      decay: velocity => owner.decay(velocity),
      destroy: () => owner.destroy(),
      get: () => owner.snapshot(false),
      getVelocity: () => owner.snapshot(true),
      set: values => owner.set(values),
      stop: () => owner.stop(),
    },
    attach: element => owner.attach(element),
  };
}
