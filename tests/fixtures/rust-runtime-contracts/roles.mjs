import {loadProbe, probe} from './loader.mjs';

export function roleRegistry(wasm) {
  return {
    listMotionRoles: wasm.list_motion_roles,
    motionRole: wasm.motion_role,
    motionRoleOf: wasm.motion_role_of,
    motionRoleIn: wasm.motion_role_in,
    registerMotionTable(id, table, {roles = [], exclude = [], rename = {}} = {}) {
      wasm.register_motion_table(id, table, roles, exclude, Object.entries(rename));
    },
    registerSpringRole: wasm.register_spring_role,
  };
}

export function timingModule(wasm) {
  return {
    timing: wasm.timing_table(), press: wasm.press_table(), reducedMotionCrossFade: wasm.fade_table(),
    registerTimingTable: wasm.register_timing_table, registerReducedMotionCrossFade: wasm.register_fade_table,
  };
}

const registry = roleRegistry(probe);
export const {listMotionRoles, motionRole, motionRoleOf, motionRoleIn, registerMotionTable, registerSpringRole} = registry;
export const {timing, press, reducedMotionCrossFade, registerTimingTable, registerReducedMotionCrossFade} = timingModule(probe);
export const legacyTiming = probe.legacy_timing_table;
export const springs = probe.spring_table();
export const scroll = probe.scroll_table();
export const DELAYS_CONTENT_TOUCHES_MS = probe.delays_content_touches_ms();
export const registerSpringsTable = probe.register_springs_table;
export const registerScrollTable = probe.register_scroll_table;
export const formatMotionRoleValue = probe.format_motion_role_value;
export const isMotionRoleId = probe.is_motion_role_id;
export const motionRoleVariable = probe.motion_role_variable;
export const parseCssEasing = probe.parse_css_easing;
export const parseMotionRoleValue = probe.parse_motion_role_value;
export const isCurve = probe.is_curve;
export const isSpring = probe.is_spring;
export const short = probe.short;
export const resolveMotion = probe.resolve_motion;
export const resolveMoveTiming = probe.resolve_move_timing;
export const resolveSettleMs = probe.resolve_settle_ms;
export const linearEasing = probe.linear_easing;
export const sampleCount = probe.sample_count;
export const themeTempo = probe.theme_tempo;

export {loadProbe, probe};
