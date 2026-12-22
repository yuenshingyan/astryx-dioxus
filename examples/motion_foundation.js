// Fixture-only bridge. The engine is the real shared src/motion implementation;
// no recipe-specific dynamics, rendering or compositor implementation lives here.
import * as motion from '../src/motion/animator.js';
import * as spring from '../src/motion/spring.js';
import * as decay from '../src/motion/decay.js';
import * as coast from '../src/motion/coast.js';
import * as presentation from '../src/motion/presentation.js';
import * as roles from '../src/motion/roles.js';
import * as resolution from '../src/motion/resolve_motion.js';
import * as reduction from '../src/private_attributes/reduced_motion.js';
import {springs} from '../src/motion/uikit/springs.js';
import {timing, reducedMotionCrossFade} from '../src/motion/uikit/timing_module.js';
const engines = new Set();
export function cleanupMotionFoundation() {
  for (const engine of engines) engine.dispose();
  engines.clear();
  delete window.__motionFoundation;
}
export function mountMotionFoundation() {
  cleanupMotionFoundation();
  window.__motionFoundation = {
    ...motion, spring, decay, coast, presentation, roles, resolution, reduction,
    springs, timing, reducedMotionCrossFade,
    create(element, options) {
      const engine = motion.createMotionEngine(element, options);
      engines.add(engine);
      return engine;
    },
    cleanup: cleanupMotionFoundation,
  };
}
