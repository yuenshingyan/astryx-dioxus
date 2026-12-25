import {probe} from './loader.mjs';

export const reducedMotionMarkProps = probe.reduced_motion_mark_props;
export const setRootReducedMotionMark = probe.set_root_reduced_motion_mark;
export const themeReducesMotion = probe.theme_reduces_motion;

export const nodeType = {
  isNode: probe.is_node, isElement: probe.is_element, isDocument: probe.is_document,
  isHTMLElement: probe.is_html_element, isShadowRoot: probe.is_shadow_root,
  isShownAsPopover: probe.is_shown_as_popover, isDialogShown: probe.is_dialog_shown,
  isDisplayedWhileClosed: probe.is_displayed_while_closed,
};
export const parentAcrossShadow = probe.parent_across_shadow;
export const containsAlongFlatTree = probe.contains_along_flat_tree;
export const deepActiveElement = probe.deep_active_element;
export const shadowHostOf = probe.shadow_host_of;
export const shadowRootsOutward = probe.shadow_roots_outward;

export function diagnostics(wasm) {
  return {
    isDebug: wasm.debug_assertions(),
    formatDevMessage: wasm.format_dev_message,
    devWarn: (component, message, ...args) => wasm.dev_warn(component, message, args),
    warnOnce: (key, component, message, ...args) => wasm.warn_once(key, component, message, args),
    devError: (component, message, ...args) => wasm.dev_error(component, message, args),
    createDevWarnings() {
      const owner = new wasm.ProbeWarnings();
      return (component, message, key) => owner.warn(component, message, key);
    },
  };
}

export function sharedRealm(wasm) {
  const realmValue = (key, create, accept = () => true) => wasm.realm_value(key, create, accept);
  return {
    sharedKey: wasm.shared_key, realmValue,
    sharedState: (name, version, create) => realmValue(wasm.shared_key(name, version), create),
    sharedWeakMap: wasm.shared_weak_map, sharedWeakSet: wasm.shared_weak_set,
  };
}
