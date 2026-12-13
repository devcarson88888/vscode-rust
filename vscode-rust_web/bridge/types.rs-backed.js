// Rust-core-backed drop-in for VS Code 1.150 base/common/types.js
// Rust core handles scalar/JSON value predicates; JS-structure predicates
// (isFunction/isObject/isIterable/...) stay as Microsoft's originals because
// they inspect runtime JS shapes that do not survive a JSON/WASM boundary.
import * as core from '../../../rust-core.js';
import * as ms from './types-ms.js';
export * from './types-ms.js';
const J = (v) => JSON.stringify(v);
const ok = (v) => v !== undefined && typeof v !== 'function' && typeof v !== 'symbol';
export const isString = (v) => ok(v) ? core.isString(J(v)) : ms.isString(v);
export const isNumber = (v) => ok(v) ? core.isNumber(J(v)) : ms.isNumber(v);
export const isBoolean = (v) => ok(v) ? core.isBoolean(J(v)) : ms.isBoolean(v);
