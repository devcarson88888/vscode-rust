// Rust-core-backed drop-in for VS Code 1.150 base/common/range.js
// The `Range` namespace keeps Microsoft's exact shape; pure integer inputs
// run in the translated Rust core (WASM). Non-finite/non-integer values fall
// back to the original implementation so JS semantics are preserved.
import * as core from '../../../rust-core.js';
import * as ms from './range-ms.js';

const ok = (...xs) => xs.every((x) => typeof x === 'number' && Number.isFinite(x) && Number.isInteger(x));

export const Range = {
  intersect(one, other) {
    if (!ok(one.start, one.end, other.start, other.end)) return ms.Range.intersect(one, other);
    const a = Array.from(core.rangeIntersect(one.start, one.end, other.start, other.end));
    return { start: a[0], end: a[1] };
  },
  isEmpty(range) {
    if (!ok(range.start, range.end)) return ms.Range.isEmpty(range);
    return core.rangeIsEmpty(range.start, range.end);
  },
  intersects(one, other) {
    if (!ok(one.start, one.end, other.start, other.end)) return ms.Range.intersects(one, other);
    return core.rangeIntersects(one.start, one.end, other.start, other.end);
  },
  relativeComplement(one, other) {
    if (!ok(one.start, one.end, other.start, other.end)) return ms.Range.relativeComplement(one, other);
    return JSON.parse(core.rangeRelativeComplement(one.start, one.end, other.start, other.end));
  },
};
