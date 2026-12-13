// Rust-core-backed drop-in for VS Code 1.150 base/common/uint.js
import * as core from '../../../rust-core.js';
import * as ms from './uint-ms.js';
export * from './uint-ms.js';
const bad = (v) => v === undefined || v === null || Number.isNaN(v);
export const Constants = JSON.parse(core.uintConstants());
export const toUint8 = (v) => bad(v) ? ms.toUint8(v) : core.toUint8(v);
export const toUint32 = (v) => bad(v) ? ms.toUint32(v) : core.toUint32(v);
