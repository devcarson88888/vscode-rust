// Rust-core-backed drop-in for VS Code 1.150 base/common/objects.js
// Pure JSON-value functions (equals/safeStringify/stableStringify) run in the
// translated Rust core. Functions requiring JS object identity, prototype or
// in-place mutation (deepClone/deepFreeze/mixin/distinct/getCaseInsensitive)
// stay with Microsoft's original implementation: a JSON/WASM round-trip would
// silently return a different object and break editor invariants.
import * as core from '../../../rust-core.js';
import * as ms from './objects-ms.js';
export * from './objects-ms.js';
const S = (v) => { try { const s = JSON.stringify(v); return typeof s === 'string' ? s : null; } catch { return null; } };
const f = (fn, ...args) => {
  const js = args.map(S);
  return js.every((s) => s !== null) ? fn(...js) : null;
};
export const deepClone = ms.deepClone;
export const deepFreeze = ms.deepFreeze;
export const mixin = ms.mixin;
export const distinct = ms.distinct;
export const getCaseInsensitive = ms.getCaseInsensitive;
export const equals = (a, b) => { const r = f(core.equals, a, b); return r === null ? ms.equals(a, b) : r; };
export const safeStringify = (v) => { const r = f(core.safeStringify, v); return r === null ? ms.safeStringify(v) : r; };
export const stableStringify = (v) => { const r = f(core.stableStringify, v); return r === null ? ms.stableStringify(v) : r; };
