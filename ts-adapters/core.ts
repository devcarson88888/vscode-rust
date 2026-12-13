/*---------------------------------------------------------------------------------------------
 *  Adapter layer: Microsoft's VS Code TypeScript UI  ->  Rust core (WebAssembly)
 *
 *  These modules expose the SAME function names Microsoft's code imports
 *  (isUUID, generateUuid, clamp, equals, ...), but the implementations run in
 *  the Rust core compiled from src/vs/base/common/*.rs.
 *
 *  Usage in Microsoft's VS Code source tree: point the import of a base/common
 *  module at these adapters, e.g.
 *      import { isUUID } from '<repo>/ts-adapters/vs/base/common/uuid';
 *  See docs/WASM_INTEGRATION.md.
 *--------------------------------------------------------------------------------------------*/

import init, * as wasm from '../../wasm/vscode_core.js';

let ready: Promise<void> | null = null;

/** Initialize the WASM core. Safe to call multiple times. */
export function initCore(): Promise<void> {
	if (!ready) {
		ready = init().then(() => undefined);
	}
	return ready;
}

/** Throw if the core has not been initialized yet. */
function ensure(): void {
	// wasm-bindgen throws a clear error if called before init; we surface a
	// friendlier hint here.
	if (!ready) {
		throw new Error('[vscode-core] call await initCore() before using core functions');
	}
}

const stringify = (value: unknown): string => {
	if (value === undefined) { return 'null'; }
	try { return JSON.stringify(value); } catch { return 'null'; }
};
const parse = <T>(json: string): T => JSON.parse(json) as T;

export const core = {
	init: initCore,
	info: (): unknown => { ensure(); return parse(wasm.coreInfo()); },
};

// base/common/uuid.ts
// Microsoft's original draws 16 bytes from WebCrypto. The pure Rust core takes
// those bytes from the host; we supply them here exactly as uuid.ts does.
const uuidBytes = (): Uint8Array => {
	const bytes = new Uint8Array(16);
	if (typeof crypto !== 'undefined' && crypto.getRandomValues) {
		crypto.getRandomValues(bytes);
	} else {
		for (let i = 0; i < 16; i++) { bytes[i] = Math.floor(Math.random() * 256); }
	}
	return bytes;
};
export const isUUID = (value: string): boolean => { ensure(); return wasm.isUUID(value); };
export const generateUuid = (): string => { ensure(); return wasm.generateUuid(uuidBytes()); };
export const prefixedUuid = (namespace: string): string => { ensure(); return wasm.prefixedUuid(namespace, uuidBytes()); };

// base/common/numbers.ts
export const clamp = (value: number, min: number, max: number): number => { ensure(); return wasm.clamp(value, min, max); };
export const formatTokenCount = (count: number): string => { ensure(); return wasm.formatTokenCount(count); };
export const rot = (index: number, modulo: number): number => { ensure(); return Number(wasm.rot(BigInt(index), BigInt(modulo))); };
export const isPointWithinTriangle = (
	x: number, y: number, ax: number, ay: number, bx: number, by: number, cx: number, cy: number,
): boolean => { ensure(); return wasm.isPointWithinTriangle(x, y, ax, ay, bx, by, cx, cy); };
export const randomChance = (p: number): boolean => { ensure(); return wasm.randomChance(p, Math.random()); };

// base/common/uint.ts
export const toUint8 = (v: number): number => { ensure(); return wasm.toUint8(v); };
export const toUint32 = (v: number): number => { ensure(); return wasm.toUint32(v); };
export const uintConstants = (): Record<string, number> => { ensure(); return parse(wasm.uintConstants()); };

// base/common/types.ts
export const isString = (v: unknown): boolean => { ensure(); return wasm.isString(stringify(v)); };
export const isStringArray = (v: unknown): boolean => { ensure(); return wasm.isStringArray(stringify(v)); };
export const isObject = (v: unknown): boolean => { ensure(); return wasm.isObject(stringify(v)); };
export const isNumber = (v: unknown): boolean => { ensure(); return wasm.isNumber(stringify(v)); };
export const isBoolean = (v: unknown): boolean => { ensure(); return wasm.isBoolean(stringify(v)); };
export const isIterable = (v: unknown): boolean => { ensure(); return wasm.isIterable(stringify(v)); };
export const isUndefinedOrNull = (v: unknown): boolean => { ensure(); return wasm.isUndefinedOrNull(stringify(v)); };
export const isEmptyObject = (v: unknown): boolean => { ensure(); return wasm.isEmptyObject(stringify(v)); };
export const assertType = (condition: unknown, type?: string): void => { ensure(); wasm.assertType(Boolean(condition), type ?? null); };

// base/common/objects.ts
export const deepClone = <T>(obj: T): T => { ensure(); return parse(wasm.deepClone(stringify(obj))); };
export const deepFreeze = <T>(obj: T): T => { ensure(); return parse(wasm.deepFreeze(stringify(obj))); };
export const mixin = <T>(destination: T, source: unknown, overwrite = true): T => {
	ensure(); return parse(wasm.mixin(stringify(destination), stringify(source), overwrite));
};
export const equals = (one: unknown, other: unknown): boolean => { ensure(); return wasm.equals(stringify(one), stringify(other)); };
export const safeStringify = (obj: unknown): string => { ensure(); return wasm.safeStringify(stringify(obj)); };
export const stableStringify = (value: unknown): string => { ensure(); return wasm.stableStringify(stringify(value)); };
export const distinct = <T>(base: T, target: T): T => { ensure(); return parse(wasm.distinct(stringify(base), stringify(target))); };
export const getCaseInsensitive = (target: object, key: string): unknown => {
	ensure(); return parse(wasm.getCaseInsensitive(stringify(target), key));
};

// base/common/charCode.ts
export const charCode = (): Record<string, number> => { ensure(); return parse(wasm.charCode()); };
