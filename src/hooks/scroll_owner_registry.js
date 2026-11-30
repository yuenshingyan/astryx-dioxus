// One private registry per DOM realm, shared by the native scroll controllers.
const scrollOwnerKey = Symbol.for('astryx.scroll-owners.v1');
const scrollOwners = globalThis[scrollOwnerKey] ??= new WeakMap();
