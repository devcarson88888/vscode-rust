/* tslint:disable */
/* eslint-disable */

export function assertType(condition: boolean, type_name?: string | null): void;

export function barrierCreate(): number;

export function barrierIsOccupied(handle: number): boolean;

export function barrierLeave(handle: number): void;

/**
 * Mirrors `_isOccupied = true` when free. `true` means the caller acquired it.
 */
export function barrierTryEnter(handle: number): boolean;

export function charCode(): any;

export function clamp(value: number, min: number, max: number): number;

export function coreInfo(): any;

/**
 * Returns 1 if the wrapped function should run on the next call (a JS callback
 * is invoked from the `didRun` export). Full closure wrapping stays in TS;
 * this exposes the ported single-call state machine for parity checks.
 */
export function createSingleCallFunctionProbe(): any;

export function deepClone(value_json: string): string;

export function deepFreeze(value_json: string): string;

export function distinct(base_json: string, target_json: string): string;

export function equals(one_json: string, other_json: string): boolean;

export function formatTokenCount(count: number): string;

export function formatUuid(bytes: Uint8Array | number[]): string;

/**
 * Generate a UUID v4 from 16 seed bytes supplied by the JS host.
 * Microsoft's uuid.ts draws from WebCrypto; the pure core cannot call
 * `crypto` or `SystemTime` itself, so the host owns randomness here.
 */
export function generateUuid(bytes: Uint8Array | number[]): string;

export function getCaseInsensitive(target_json: string, key: string): any;

export function hierarchicalKindAppend(base: string, parts_json: string): string;

export function hierarchicalKindContains(a: string, b: string): boolean;

export function hierarchicalKindIntersects(a: string, b: string): boolean;

export function idGeneratorCreate(prefix: string): number;

export function idGeneratorNext(handle: number): string;

export function isArrayOf(value_json: string): boolean;

export function isBoolean(value_json: string): boolean;

export function isEmptyObject(value_json: string): boolean;

export function isFunction(value_json: string): boolean;

export function isIterable(value_json: string): boolean;

export function isNumber(value_json: string): boolean;

export function isObject(value_json: string): boolean;

export function isPointWithinTriangle(x: number, y: number, ax: number, ay: number, bx: number, by: number, cx: number, cy: number): boolean;

export function isString(value_json: string): boolean;

export function isStringArray(value_json: string): boolean;

export function isTypedArray(value_json: string): boolean;

export function isUUID(value: string): boolean;

export function isUndefinedOrNull(value_json: string): boolean;

export function mixin(dest_json: string, source_json: string, overwrite: boolean): string;

export function prefixedUuid(namespace: string, bytes: Uint8Array | number[]): string;

export function randomChance(p: number, random: number): boolean;

export function rangeIntersect(one_start: number, one_end: number, other_start: number, other_end: number): Int32Array;

export function rangeIntersects(one_start: number, one_end: number, other_start: number, other_end: number): boolean;

export function rangeIsEmpty(start: number, end: number): boolean;

export function rangeRelativeComplement(one_start: number, one_end: number, other_start: number, other_end: number): any;

export function rot(index: bigint, modulo: bigint): bigint;

export function safeStringify(value_json: string): string;

export function severityFromValue(value: string): number;

export function severityToString(value: number): string;

export function stableStringify(value_json: string): string;

export function toUint32(v: number): number;

export function toUint8(v: number): number;

export function uintConstants(): any;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly assertType: (a: number, b: number, c: number, d: number) => void;
    readonly barrierCreate: () => number;
    readonly barrierIsOccupied: (a: number, b: number) => void;
    readonly barrierLeave: (a: number, b: number) => void;
    readonly barrierTryEnter: (a: number, b: number) => void;
    readonly charCode: () => any;
    readonly clamp: (a: number, b: number, c: number) => number;
    readonly coreInfo: () => any;
    readonly createSingleCallFunctionProbe: () => any;
    readonly deepClone: (a: number, b: number, c: number) => void;
    readonly deepFreeze: (a: number, b: number, c: number) => void;
    readonly distinct: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly equals: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly formatTokenCount: (a: number, b: number) => void;
    readonly formatUuid: (a: number, b: number, c: number) => void;
    readonly generateUuid: (a: number, b: number, c: number) => void;
    readonly getCaseInsensitive: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly hierarchicalKindAppend: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly hierarchicalKindContains: (a: number, b: number, c: number, d: number) => number;
    readonly hierarchicalKindIntersects: (a: number, b: number, c: number, d: number) => number;
    readonly idGeneratorCreate: (a: number, b: number) => number;
    readonly idGeneratorNext: (a: number, b: number) => void;
    readonly isArrayOf: (a: number, b: number) => number;
    readonly isBoolean: (a: number, b: number) => number;
    readonly isEmptyObject: (a: number, b: number) => number;
    readonly isFunction: (a: number, b: number) => number;
    readonly isIterable: (a: number, b: number) => number;
    readonly isNumber: (a: number, b: number) => number;
    readonly isObject: (a: number, b: number) => number;
    readonly isPointWithinTriangle: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number) => number;
    readonly isString: (a: number, b: number) => number;
    readonly isStringArray: (a: number, b: number) => number;
    readonly isTypedArray: (a: number, b: number) => number;
    readonly isUUID: (a: number, b: number) => number;
    readonly isUndefinedOrNull: (a: number, b: number) => number;
    readonly mixin: (a: number, b: number, c: number, d: number, e: number, f: number) => void;
    readonly prefixedUuid: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly randomChance: (a: number, b: number, c: number) => void;
    readonly rangeIntersect: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly rangeIntersects: (a: number, b: number, c: number, d: number) => number;
    readonly rangeIsEmpty: (a: number, b: number) => number;
    readonly rangeRelativeComplement: (a: number, b: number, c: number, d: number) => any;
    readonly rot: (a: bigint, b: bigint) => bigint;
    readonly safeStringify: (a: number, b: number, c: number) => void;
    readonly severityFromValue: (a: number, b: number) => number;
    readonly severityToString: (a: number, b: number) => void;
    readonly stableStringify: (a: number, b: number, c: number) => void;
    readonly toUint32: (a: number) => number;
    readonly toUint8: (a: number) => number;
    readonly uintConstants: () => any;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_add_to_stack_pointer: (a: number) => number;
    readonly __wbindgen_export: (a: number, b: number) => number;
    readonly __wbindgen_export2: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_export3: (a: number, b: number, c: number) => void;
    readonly __wbindgen_export4: (a: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
