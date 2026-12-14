// Rust-core-backed drop-in for VS Code 1.150 base/common/types.js
// Rust core handles scalar/JSON value predicates; JS-structure predicates
// (isFunction/isObject/isIterable/...) stay as Microsoft's originals because
// they inspect runtime JS shapes that do not survive a JSON/WASM boundary.
import * as core from '../../../rust-core.js';
import * as ms from './types-ms.js';
export * from './types-ms.js';
const J = (v) => { try { const s = JSON.stringify(v); return typeof s === 'string' ? s : null; } catch { return null; } };
const ok = (v) => v !== undefined && typeof v !== 'function' && typeof v !== 'symbol';
const probe = (fn, v, msFn) => {
  if (!ok(v)) return msFn(v);
  const s = J(v);
  return s === null ? msFn(v) : fn(s);
};
export const isString = (v) => probe(core.isString, v, ms.isString);
export const isNumber = (v) => probe(core.isNumber, v, ms.isNumber);
export const isBoolean = (v) => probe(core.isBoolean, v, ms.isBoolean);
