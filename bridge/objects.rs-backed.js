// Rust-core-backed drop-in for VS Code 1.150 base/common/objects.js
// JSON-representable values run in the translated Rust core; values that
// cannot cross a JSON boundary (undefined/functions/symbols) fall back to
// Microsoft's original implementation.
import * as core from '../../../rust-core.js';
import * as ms from './objects-ms.js';
export * from './objects-ms.js';
const S = (v) => { try { const s = JSON.stringify(v); return typeof s === 'string' ? s : null; } catch { return null; } };
const f = (fn, ...args) => {
  const js = args.map(S);
  return js.every((s) => s !== null) ? fn(...js) : null;
};
export const deepClone = (v) => { const r = f(core.deepClone, v); return r === null ? ms.deepClone(v) : JSON.parse(r); };
export const deepFreeze = (v) => { const r = f(core.deepFreeze, v); return r === null ? ms.deepFreeze(v) : JSON.parse(r); };
export const equals = (a, b) => { const r = f(core.equals, a, b); return r === null ? ms.equals(a, b) : r; };
export const safeStringify = (v) => { const r = f(core.safeStringify, v); return r === null ? ms.safeStringify(v) : r; };
export const stableStringify = (v) => { const r = f(core.stableStringify, v); return r === null ? ms.stableStringify(v) : r; };
export const mixin = (d, s, ow) => { const r = f(core.mixin, d, s); return r === null ? ms.mixin(d, s, ow) : JSON.parse(r); };
export const distinct = (b, t) => { const r = f(core.distinct, b, t); return r === null ? ms.distinct(b, t) : JSON.parse(r); };
export const getCaseInsensitive = (t, k) => { const js = S(t); return js === null || typeof k !== "string" ? ms.getCaseInsensitive(t, k) : core.getCaseInsensitive(js, k); };
