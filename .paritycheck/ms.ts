// Exact function bodies extracted verbatim from VS Code 1.150 src/vs/base/common.
// `_UUIDPattern` from uuid.ts:
const _UUIDPattern = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

// numbers.ts
export function clamp(value: number, min: number, max: number): number {
	return Math.min(Math.max(value, min), max);
}
export function formatTokenCount(count: number): string {
	if (count >= 1_000_000) {
		const value = count / 1_000_000;
		const floored = Math.floor(value * 10) / 10;
		return floored % 1 === 0 ? `${floored.toFixed(0)}M` : `${floored.toFixed(1)}M`;
	} else if (count > 900_000) {
		return '1M';
	} else if (count >= 1000) {
		return `${Math.round(count / 1000)}K`;
	}
	return count.toString();
}
export function rot(index: number, modulo: number): number {
	return (modulo + (index % modulo)) % modulo;
}

// uint.ts
const MAX_UINT_32 = 4294967295;
export function toUint8(v: number): number {
	if (v < 0) { return 0; }
	if (v > 255) { return 255; }
	return v | 0;
}
export function toUint32(v: number): number {
	if (v < 0) { return 0; }
	if (v > MAX_UINT_32) { return MAX_UINT_32; }
	return v | 0;
}

// uuid.ts
export function isUUID(value: string): boolean {
	return _UUIDPattern.test(value);
}

// objects.ts
export function deepClone<T>(obj: T): T {
	if (!obj || typeof obj !== 'object') { return obj; }
	if (obj instanceof RegExp) { return obj; }
	const result: any = Array.isArray(obj) ? [] : {};
	Object.entries(obj).forEach(([key, value]) => {
		result[key] = value && typeof value === 'object' ? deepClone(value) : value;
	});
	return result;
}
export function equals(one: any, other: any): boolean {
	if (one === other) { return true; }
	if (one === null || one === undefined || other === null || other === undefined) { return false; }
	if (typeof one !== typeof other) { return false; }
	if (typeof one !== 'object') { return false; }
	if ((Array.isArray(one)) !== (Array.isArray(other))) { return false; }
	let i: number; let key: string;
	if (Array.isArray(one)) {
		if (one.length !== other.length) { return false; }
		for (i = 0; i < one.length; i++) { if (!equals(one[i], other[i])) { return false; } }
	} else {
		const oneKeys: string[] = [];
		for (key in one) { oneKeys.push(key); }
		oneKeys.sort();
		const otherKeys: string[] = [];
		for (key in other) { otherKeys.push(key); }
		otherKeys.sort();
		if (!equals(oneKeys, otherKeys)) { return false; }
		for (i = 0; i < oneKeys.length; i++) {
			if (!equals(one[oneKeys[i]], other[oneKeys[i]])) { return false; }
		}
	}
	return true;
}
export function stableStringify(value: unknown): string {
	const seen = new Set<unknown>();
	const replacer = (_key: string, val: unknown) => {
		if (typeof val === 'object' && val !== null) {
			if (seen.has(val)) { return; }
			seen.add(val);
			if (!Array.isArray(val)) {
				const sorted: Record<string, unknown> = {};
				for (const k of Object.keys(val).sort()) { sorted[k] = (val as any)[k]; }
				return sorted;
			}
		}
		return val;
	};
	return JSON.stringify(value, replacer);
}

// ---- severity.ts (namespace Severity) ----
export const Severity = { Ignore: 0, Info: 1, Warning: 2, Error: 3 };
const _error='error',_warning='warning',_warn='warn',_info='info',_ignore='ignore';
const eqIgnoreCase=(a:string,b:string)=>a.toLowerCase()===b.toLowerCase();
export function severityFromValue(value: string): number {
  if (!value) return Severity.Ignore;
  if (eqIgnoreCase(_error, value)) return Severity.Error;
  if (eqIgnoreCase(_warning, value) || eqIgnoreCase(_warn, value)) return Severity.Warning;
  if (eqIgnoreCase(_info, value)) return Severity.Info;
  return Severity.Ignore;
}
export function severityToString(severity: number): string {
  switch (severity) { case Severity.Error: return _error; case Severity.Warning: return _warning; case Severity.Info: return _info; default: return _ignore; }
}

// ---- range.ts (namespace Range) ----
interface IRange { start: number; end: number; }
export function rangeIntersect(one: IRange, other: IRange): IRange {
  if (one.start >= other.end || other.start >= one.end) return { start: 0, end: 0 };
  const start = Math.max(one.start, other.start);
  const end = Math.min(one.end, other.end);
  if (end - start <= 0) return { start: 0, end: 0 };
  return { start, end };
}
export function rangeIsEmpty(range: IRange): boolean { return range.end - range.start <= 0; }
export function rangeIntersects(one: IRange, other: IRange): boolean { return !rangeIsEmpty(rangeIntersect(one, other)); }
export function rangeRelativeComplement(one: IRange, other: IRange): IRange[] {
  const result: IRange[] = [];
  const first = { start: one.start, end: Math.min(other.start, one.end) };
  const second = { start: Math.max(other.end, one.start), end: one.end };
  if (!rangeIsEmpty(first)) result.push(first);
  if (!rangeIsEmpty(second)) result.push(second);
  return result;
}

export class HK {
  value: string;
  static sep = '.';
  constructor(value: string) { this.value = value; }
  equals(other: HK): boolean { return this.value === other.value; }
  contains(other: HK): boolean { return this.equals(other) || this.value === '' || other.value.startsWith(this.value + HK.sep); }
  intersects(other: HK): boolean { return this.contains(other) || other.contains(this); }
  append(...parts: string[]): HK { return new HK((this.value ? [this.value, ...parts] : parts).join(HK.sep)); }
}
