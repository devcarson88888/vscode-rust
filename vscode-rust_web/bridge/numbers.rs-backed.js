// Rust-core-backed drop-in for VS Code 1.150 base/common/numbers.js
import * as core from '../../../rust-core.js';
import * as ms from './numbers-ms.js';
export * from './numbers-ms.js';
const bad = (...xs) => xs.some((x) => x === undefined || x === null || Number.isNaN(x));
export const clamp = (v, lo, hi) => bad(v, lo, hi) ? ms.clamp(v, lo, hi) : core.clamp(v, lo, hi);
export const formatTokenCount = (c) => bad(c) ? ms.formatTokenCount(c) : core.formatTokenCount(c);
const ints = (...xs) => xs.every(Number.isSafeInteger);
export const rot = (i, m) => bad(i, m) || !ints(i, m) ? ms.rot(i, m) : Number(core.rot(BigInt(i), BigInt(m)));
export const isPointWithinTriangle = (x, y, ax, ay, bx, by, cx, cy) =>
  bad(x, y, ax, ay, bx, by, cx, cy) ? ms.isPointWithinTriangle(x, y, ax, ay, bx, by, cx, cy)
  : core.isPointWithinTriangle(x, y, ax, ay, bx, by, cx, cy);
export const randomChance = (p) => bad(p) ? ms.randomChance(p) : core.randomChance(p, Math.random());
