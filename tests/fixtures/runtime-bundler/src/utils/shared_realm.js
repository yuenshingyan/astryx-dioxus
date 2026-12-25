// Meta Astryx utils/sharedRealm.ts, pin 476a3153417dbf75c565f7df05b0784e94ddd59e.
// See THIRD_PARTY_NOTICES.md. Dioxus-private protocol, not the React Core registry.
function sharedKey(name, version) {
  return Symbol.for(`astryx.dioxus.shared/${name}/v${version}`);
}

// A rejected collision stays untouched; this copy keeps its own fallback value.
function realmValue(key, create, accepts = () => true) {
  if (Object.hasOwn(globalThis, key)) {
    const existing = globalThis[key];
    return accepts(existing) ? existing : create();
  }
  const value = create();
  globalThis[key] = value;
  return value;
}

// Same name/version protocol as sharedKey; module and eval consumers share it.
function sharedState(name, version, create) {
  return realmValue(sharedKey(name, version), create);
}

// Keep the pinned shape/version protocol; these are not separate registries.
function sharedWeakMap(name, version) {
  return sharedState(name, version, () => new WeakMap());
}

function sharedWeakSet(name, version) {
  return sharedState(name, version, () => new WeakSet());
}
