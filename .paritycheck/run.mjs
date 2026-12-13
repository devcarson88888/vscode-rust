import { readFileSync } from 'node:fs';
import init, * as wasm from '../wasm/vscode_core.js';
import * as ms from './ms.js';

const mod = await WebAssembly.compile(readFileSync(new URL('../wasm/vscode_core_bg.wasm', import.meta.url)));
await init({ module_or_path: mod });

let pass = 0;
let fail = 0;
const J = (v) => JSON.stringify(v);
const canon = (v) => {
  if (Array.isArray(v)) return "[" + v.map(canon).join(",") + "]";
  if (v && typeof v === "object") return "{" + Object.keys(v).sort().map(k => JSON.stringify(k)+":"+canon(v[k])).join(",") + "}";
  return JSON.stringify(v);
};
function check(name, msValue, wasmValue) {
  const a = typeof msValue === 'string' ? msValue : J(msValue);
  const b = typeof wasmValue === 'string' ? wasmValue : J(wasmValue);
  if (a === b) { pass++; } else { fail++; console.log(`FAIL ${name}: MS=${a} RUST=${b}`); }
}

// numbers: clamp
for (const [v, lo, hi] of [[15,0,10],[-5,0,10],[5,0,10],[0,0,10],[10,0,10],[3.7,1,2]]) {
  check(`clamp(${v},${lo},${hi})`, ms.clamp(v, lo, hi), wasm.clamp(v, lo, hi));
}
// numbers: formatTokenCount
for (const c of [0, 5, 999, 1000, 1500, 999999, 900001, 950000, 1000000, 1500000, 1234]) {
  check(`formatTokenCount(${c})`, ms.formatTokenCount(c), wasm.formatTokenCount(c));
}
// numbers: rot
for (const [i, m] of [[13,10],[-1,10],[25,7],[0,5],[5,5],[100,12]]) {
  check(`rot(${i},${m})`, ms.rot(i, m), Number(wasm.rot(BigInt(i), BigInt(m))));
}
// uint
for (const v of [-1, 0, 1, 255, 256, 4294967295, 4294967296, 12345]) {
  check(`toUint8(${v})`, ms.toUint8(v), wasm.toUint8(v));
  check(`toUint32(${v})`, ms.toUint32(v), wasm.toUint32(v));
}
// uuid isUUID
for (const s of [
  'd400578f-bdc2-444a-b08e-2cca6806a442',
  '123E4567-E89B-12D3-A456-426614174000',
  'not-a-uuid',
  '123e4567e89b12d3a456426614174000',
  '123e4567-e89b-12d3-a456-42661417400g',
]) {
  check(`isUUID(${s})`, ms.isUUID(s), wasm.isUUID(s));
}
// objects deepClone
for (const o of [{ a: 1 }, { a: [1, 2], b: { c: 3 } }, [1, [2, 3]], null, 42]) {
  check(`deepClone(${J(o)})`, ms.deepClone(o), JSON.parse(wasm.deepClone(J(o))));
}
// objects equals
const pairs = [
  [{ a: 1, b: 2 }, { a: 1, b: 2 }],
  [{ a: 1 }, { a: 2 }],
  [[1, 2, 3], [1, 2, 3]],
  [[1, 2], [2, 1]],
  [{ x: { y: 1 } }, { x: { y: 1 } }],
  [null, undefined],
  [5, 5],
];
for (const [a, b] of pairs) {
  // JSON cannot represent `undefined`; skip that one pair (documented limit).
  if (a === undefined || b === undefined) continue;
  check(`equals(${J(a)},${J(b)})`, ms.equals(a, b), wasm.equals(J(a), J(b)));
}
// stableStringify
for (const o of [{ b: 1, a: 2 }, { z: { y: 1, x: 2 }, a: 3 }, [3, 1, 2]]) {
  check(`stableStringify(${J(o)})`, ms.stableStringify(o), wasm.stableStringify(J(o)));
}


// ---- severity.ts ----
for (const v of ['', 'error', 'ERROR', 'Warning', 'wArN', 'info', 'INFO', 'bogus', 'ignore']) {
  check(`severityFromValue(${v})`, ms.severityFromValue(v), wasm.severityFromValue(v));
}
for (const s of [0,1,2,3]) {
  check(`severityToString(${s})`, ms.severityToString(s), wasm.severityToString(s));
}
// ---- range.ts ----
const ranges = [[0,5,3,8],[0,5,5,8],[0,5,6,8],[10,20,0,30],[0,10,3,7],[0,10,0,10],[-5,5,0,10]];
for (const [s1,e1,s2,e2] of ranges) {
  const msi = ms.rangeIntersect({start:s1,end:e1},{start:s2,end:e2});
  const arr = Array.from(wasm.rangeIntersect(s1,e1,s2,e2));
  check(`rangeIntersect(${s1},${e1},${s2},${e2})`, J(msi), J({start:arr[0],end:arr[1]}));
  check(`rangeIntersects(${s1},${e1},${s2},${e2})`,
    ms.rangeIntersects({start:s1,end:e1},{start:s2,end:e2}), wasm.rangeIntersects(s1,e1,s2,e2));
  check(`rangeRelativeComplement(${s1},${e1},${s2},${e2})`,
    canon(ms.rangeRelativeComplement({start:s1,end:e1},{start:s2,end:e2})), canon(JSON.parse(wasm.rangeRelativeComplement(s1,e1,s2,e2))));

}
for (const [s,e] of [[0,5],[4,4],[5,0],[-3,2]]) {
  check(`rangeIsEmpty(${s},${e})`, ms.rangeIsEmpty({start:s,end:e}), wasm.rangeIsEmpty(s,e));
}
// ---- hierarchicalKind.ts ----
for (const [a,b] of [['test.foo','test.foo'],['test.foo','test.foo.bar'],['test.foo','test.foobar'],['','test.foo'],['test','test.foo.bar'],['a.b','a.c']]) {
  check(`HK.contains(${a},${b})`, new ms.HK(a).contains(new ms.HK(b)), wasm.hierarchicalKindContains(a,b));
  check(`HK.intersects(${a},${b})`, new ms.HK(a).intersects(new ms.HK(b)), wasm.hierarchicalKindIntersects(a,b));
}
for (const [base,parts] of [['', ['a','b']], ['a', ['b','c']], ['x.y', ['z']]]) {
  check(`HK.append(${base},${J(parts)})`, new ms.HK(base).append(...parts).value, wasm.hierarchicalKindAppend(base, J(parts)));
}

console.log(`\nPARITY RESULT: ${pass} passed, ${fail} failed`);
process.exit(fail ? 1 : 0);
