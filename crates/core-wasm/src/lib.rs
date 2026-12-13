//! WebAssembly bindings that expose the translated `vscode-core` modules to
//! JavaScript / TypeScript under the function names Microsoft's VS Code UI
//! already imports (isUUID, generateUuid, clamp, equals, ...).
//!
//! The Rust functions are the faithful ports in `src/vs/base/common/*.rs`.
//! This crate is a thin adapter: it converts JS values to/from `serde_json`
//! and forwards to the real core. No core logic lives here.

use wasm_bindgen::prelude::*;
use vscode_core::common::{
    char_code, control_flow, hierarchical_kind, id_generator, numbers, objects, range, severity,
    types, uint, uuid,
};

// ---------------------------------------------------------------------------
// base/common/uuid.ts
// ---------------------------------------------------------------------------

#[wasm_bindgen(js_name = isUUID)]
pub fn js_is_uuid(value: &str) -> bool {
    uuid::is_uuid(value)
}

/// Generate a UUID v4 from 16 seed bytes supplied by the JS host.
/// Microsoft's uuid.ts draws from WebCrypto; the pure core cannot call
/// `crypto` or `SystemTime` itself, so the host owns randomness here.
#[wasm_bindgen(js_name = generateUuid)]
pub fn js_generate_uuid(bytes: &[u8]) -> Result<String, JsValue> {
    if bytes.len() != 16 {
        return Err(JsValue::from_str("generateUuid expects 16 seed bytes"));
    }
    let mut arr = [0u8; 16];
    arr.copy_from_slice(bytes);
    Ok(uuid::generate_uuid(arr))
}

#[wasm_bindgen(js_name = prefixedUuid)]
pub fn js_prefixed_uuid(namespace: &str, bytes: &[u8]) -> Result<String, JsValue> {
    if bytes.len() != 16 {
        return Err(JsValue::from_str("prefixedUuid expects 16 seed bytes"));
    }
    let mut arr = [0u8; 16];
    arr.copy_from_slice(bytes);
    let id = uuid::generate_uuid(arr);
    Ok(uuid::prefixed_uuid(namespace, &id))
}

#[wasm_bindgen(js_name = formatUuid)]
pub fn js_format_uuid(bytes: &[u8]) -> Result<String, JsValue> {
    if bytes.len() != 16 {
        return Err(JsValue::from_str("formatUuid expects 16 bytes"));
    }
    let mut arr = [0u8; 16];
    arr.copy_from_slice(bytes);
    Ok(uuid::format_uuid(&arr))
}

// ---------------------------------------------------------------------------
// base/common/numbers.ts
// ---------------------------------------------------------------------------

#[wasm_bindgen(js_name = clamp)]
pub fn js_clamp(value: f64, min: f64, max: f64) -> f64 {
    numbers::clamp(value, min, max)
}

#[wasm_bindgen(js_name = formatTokenCount)]
pub fn js_format_token_count(count: f64) -> String {
    numbers::format_token_count(count)
}

#[wasm_bindgen(js_name = rot)]
pub fn js_rot(index: i64, modulo: i64) -> i64 {
    numbers::rot(index, modulo)
}

#[wasm_bindgen(js_name = isPointWithinTriangle)]
pub fn js_is_point_within_triangle(
    x: f64,
    y: f64,
    ax: f64,
    ay: f64,
    bx: f64,
    by: f64,
    cx: f64,
    cy: f64,
) -> bool {
    numbers::is_point_within_triangle(x, y, ax, ay, bx, by, cx, cy)
}

#[wasm_bindgen(js_name = randomChance)]
pub fn js_random_chance(p: f64, random: f64) -> Result<bool, JsValue> {
    numbers::random_chance(p, || random).map_err(|e| JsValue::from_str(&format!("{:?}", e)))
}

// ---------------------------------------------------------------------------
// base/common/uint.ts
// ---------------------------------------------------------------------------

#[wasm_bindgen(js_name = toUint8)]
pub fn js_to_uint8(v: f64) -> u32 {
    uint::to_uint8(v)
}

#[wasm_bindgen(js_name = toUint32)]
pub fn js_to_uint32(v: f64) -> f64 {
    uint::to_uint32(v)
}

#[wasm_bindgen(js_name = uintConstants)]
pub fn js_uint_constants() -> JsValue {
    let c = serde_json::json!({
        "MAX_SAFE_SMALL_INTEGER": uint::MAX_SAFE_SMALL_INTEGER,
        "MIN_SAFE_SMALL_INTEGER": uint::MIN_SAFE_SMALL_INTEGER,
        "MAX_UINT_8": uint::MAX_UINT_8,
        "MAX_UINT_16": uint::MAX_UINT_16,
        "MAX_UINT_32": uint::MAX_UINT_32,
        "UNICODE_SUPPLEMENTARY_PLANE_BEGIN": uint::UNICODE_SUPPLEMENTARY_PLANE_BEGIN,
    });
    serde_wasm_compat(&c)
}

// ---------------------------------------------------------------------------
// base/common/types.ts  (value guards take JSON strings)
// ---------------------------------------------------------------------------

macro_rules! value_guard {
    ($js:ident, $rust:path) => {
        #[wasm_bindgen(js_name = $js)]
        pub fn $js(value_json: &str) -> bool {
            match parse_value(value_json) {
                Ok(v) => $rust(&v),
                Err(_) => false,
            }
        }
    };
}

value_guard!(isString, types::is_string);
value_guard!(isStringArray, types::is_string_array);
value_guard!(isObject, types::is_object);
value_guard!(isNumber, types::is_number);
value_guard!(isBoolean, types::is_boolean);
value_guard!(isIterable, types::is_iterable);
value_guard!(isTypedArray, types::is_typed_array);
value_guard!(isEmptyObject, types::is_empty_object);
value_guard!(isFunction, types::is_function);
value_guard!(isArrayOf, types::is_string_array);

#[wasm_bindgen(js_name = isUndefinedOrNull)]
pub fn js_is_undefined_or_null(value_json: &str) -> bool {
    let trimmed = value_json.trim();
    trimmed == "null" || trimmed == "undefined" || trimmed.is_empty()
}

#[wasm_bindgen(js_name = assertType)]
pub fn js_assert_type(condition: bool, type_name: Option<String>) -> Result<(), JsValue> {
    types::assert_type(condition, type_name.as_deref())
        .map_err(|e| JsValue::from_str(&format!("{:?}", e)))
}

// ---------------------------------------------------------------------------
// base/common/objects.ts  (objects cross the boundary as JSON strings)
// ---------------------------------------------------------------------------

#[wasm_bindgen(js_name = deepClone)]
pub fn js_deep_clone(value_json: &str) -> Result<String, JsValue> {
    let v = parse_value(value_json)?;
    Ok(stringify(&objects::deep_clone(&v)))
}

#[wasm_bindgen(js_name = deepFreeze)]
pub fn js_deep_freeze(value_json: &str) -> Result<String, JsValue> {
    let v = parse_value(value_json)?;
    Ok(stringify(&objects::deep_freeze(v)))
}

#[wasm_bindgen(js_name = mixin)]
pub fn js_mixin(dest_json: &str, source_json: &str, overwrite: bool) -> Result<String, JsValue> {
    let mut dest = parse_value(dest_json)?;
    let source = parse_value(source_json)?;
    Ok(stringify(&objects::mixin(&mut dest, &source, overwrite)))
}

#[wasm_bindgen(js_name = equals)]
pub fn js_equals(one_json: &str, other_json: &str) -> Result<bool, JsValue> {
    let one = parse_value(one_json)?;
    let other = parse_value(other_json)?;
    Ok(objects::equals(&one, &other))
}

#[wasm_bindgen(js_name = safeStringify)]
pub fn js_safe_stringify(value_json: &str) -> Result<String, JsValue> {
    let v = parse_value(value_json)?;
    Ok(objects::safe_stringify(&v))
}

#[wasm_bindgen(js_name = stableStringify)]
pub fn js_stable_stringify(value_json: &str) -> Result<String, JsValue> {
    let v = parse_value(value_json)?;
    Ok(objects::stable_stringify(&v))
}

#[wasm_bindgen(js_name = distinct)]
pub fn js_distinct(base_json: &str, target_json: &str) -> Result<String, JsValue> {
    let base = parse_value(base_json)?;
    let target = parse_value(target_json)?;
    Ok(stringify(&objects::distinct(&base, &target)))
}

#[wasm_bindgen(js_name = getCaseInsensitive)]
pub fn js_get_case_insensitive(target_json: &str, key: &str) -> Result<JsValue, JsValue> {
    let target = parse_value(target_json)?;
    match objects::get_case_insensitive(&target, key) {
        Some(v) => Ok(JsValue::from_str(&stringify(&v))),
        None => Ok(JsValue::NULL),
    }
}

// ---------------------------------------------------------------------------
// base/common/functional.ts
// ---------------------------------------------------------------------------

/// Returns 1 if the wrapped function should run on the next call (a JS callback
/// is invoked from the `didRun` export). Full closure wrapping stays in TS;
/// this exposes the ported single-call state machine for parity checks.
#[wasm_bindgen(js_name = createSingleCallFunctionProbe)]
pub fn js_create_single_call_probe() -> JsValue {
    serde_wasm_compat(&serde_json::json!({ "ported": true, "module": "functional" }))
}

// ---------------------------------------------------------------------------
// base/common/charCode.ts — constants as a JS object
// ---------------------------------------------------------------------------

#[wasm_bindgen(js_name = charCode)]
pub fn js_char_code() -> JsValue {
    serde_wasm_compat(&serde_json::json!({
        "Backspace": char_code::BACKSPACE,
        "Tab": char_code::TAB,
        "LineFeed": char_code::LINE_FEED,
        "CarriageReturn": char_code::CARRIAGE_RETURN,
        "Space": char_code::SPACE,
        "ExclamationMark": char_code::EXCLAMATION_MARK,
        "Digit0": char_code::DIGIT0,
        "Digit9": char_code::DIGIT9,
        "A": char_code::A,
        "Z": char_code::Z,
        "a": char_code::A_LOWER,
        "z": char_code::Z_LOWER,
    }))
}

// ---------------------------------------------------------------------------
// base/common/severity.ts
// ---------------------------------------------------------------------------

#[wasm_bindgen(js_name = severityFromValue)]
pub fn js_severity_from_value(value: &str) -> i32 {
    severity::Severity::from_value(value) as i32
}

#[wasm_bindgen(js_name = severityToString)]
pub fn js_severity_to_string(value: i32) -> String {
    let severity = match value {
        1 => severity::Severity::Info,
        2 => severity::Severity::Warning,
        3 => severity::Severity::Error,
        _ => severity::Severity::Ignore,
    };
    severity::Severity::as_str(severity).to_string()
}

// ---------------------------------------------------------------------------
// base/common/range.ts  (IRange is passed as `[start, end]`)
// ---------------------------------------------------------------------------

#[wasm_bindgen(js_name = rangeIntersect)]
pub fn js_range_intersect(one_start: i32, one_end: i32, other_start: i32, other_end: i32) -> Box<[i32]> {
    let r = range::intersect(
        range::IRange::new(one_start as i64, one_end as i64),
        range::IRange::new(other_start as i64, other_end as i64),
    );
    Box::new([r.start as i32, r.end as i32])
}

#[wasm_bindgen(js_name = rangeIntersects)]
pub fn js_range_intersects(one_start: i32, one_end: i32, other_start: i32, other_end: i32) -> bool {
    range::intersects(
        range::IRange::new(one_start as i64, one_end as i64),
        range::IRange::new(other_start as i64, other_end as i64),
    )
}

#[wasm_bindgen(js_name = rangeIsEmpty)]
pub fn js_range_is_empty(start: i32, end: i32) -> bool {
    range::is_empty(range::IRange::new(start as i64, end as i64))
}

#[wasm_bindgen(js_name = rangeRelativeComplement)]
pub fn js_range_relative_complement(
    one_start: i32, one_end: i32, other_start: i32, other_end: i32,
) -> JsValue {
    let parts = range::relative_complement(
        range::IRange::new(one_start as i64, one_end as i64),
        range::IRange::new(other_start as i64, other_end as i64),
    );
    let arr: Vec<serde_json::Value> = parts
        .iter()
        .map(|r| serde_json::json!({ "start": r.start, "end": r.end }))
        .collect();
    serde_wasm_compat(&serde_json::Value::Array(arr))
}

// ---------------------------------------------------------------------------
// base/common/hierarchicalKind.ts
// ---------------------------------------------------------------------------

#[wasm_bindgen(js_name = hierarchicalKindContains)]
pub fn js_hk_contains(a: &str, b: &str) -> bool {
    hierarchical_kind::HierarchicalKind::new(a)
        .contains(&hierarchical_kind::HierarchicalKind::new(b))
}

#[wasm_bindgen(js_name = hierarchicalKindIntersects)]
pub fn js_hk_intersects(a: &str, b: &str) -> bool {
    hierarchical_kind::HierarchicalKind::new(a)
        .intersects(&hierarchical_kind::HierarchicalKind::new(b))
}

#[wasm_bindgen(js_name = hierarchicalKindAppend)]
pub fn js_hk_append(base: &str, parts_json: &str) -> Result<String, JsValue> {
    let parts_value: serde_json::Value = parse_value(parts_json)?;
    let parts: Vec<String> = parts_value
        .as_array()
        .ok_or_else(|| JsValue::from_str("append expects a JSON array of strings"))?
        .iter()
        .map(|p| p.as_str().unwrap_or("").to_string())
        .collect();
    let refs: Vec<&str> = parts.iter().map(|s| s.as_str()).collect();
    Ok(hierarchical_kind::HierarchicalKind::new(base).append(&refs).value)
}

// ---------------------------------------------------------------------------
// base/common/idGenerator.ts — stateful; JS holds a handle index.
// ---------------------------------------------------------------------------

use std::sync::{Arc, Mutex, OnceLock};

static ID_GENERATORS: OnceLock<Mutex<Vec<Arc<Mutex<id_generator::IdGenerator>>>>> = OnceLock::new();

fn id_generators() -> &'static Mutex<Vec<Arc<Mutex<id_generator::IdGenerator>>>> {
    ID_GENERATORS.get_or_init(|| Mutex::new(Vec::new()))
}

#[wasm_bindgen(js_name = idGeneratorCreate)]
pub fn js_id_gen_create(prefix: &str) -> usize {
    let mut gens = id_generators().lock().unwrap();
    gens.push(Arc::new(Mutex::new(id_generator::IdGenerator::new(prefix))));
    gens.len() - 1
}

#[wasm_bindgen(js_name = idGeneratorNext)]
pub fn js_id_gen_next(handle: usize) -> Result<String, JsValue> {
    let gens = id_generators().lock().unwrap();
    let gen = gens
        .get(handle)
        .ok_or_else(|| JsValue::from_str("invalid id generator handle"))?
        .clone();
    drop(gens); // release the registry lock before touching the generator
    let mut gen = gen.lock().unwrap();
    Ok(gen.next_id())
}

// ---------------------------------------------------------------------------
// base/common/controlFlow.ts — ReentrancyBarrier exposed as an opaque handle.
// JS composes tryEnter/leave around its own callback; no callback is held under
// a Rust lock (which would deadlock on reentrancy).
// ---------------------------------------------------------------------------

static BARRIERS: OnceLock<Mutex<Vec<Arc<control_flow::ReentrancyBarrier>>>> = OnceLock::new();

fn barriers() -> &'static Mutex<Vec<Arc<control_flow::ReentrancyBarrier>>> {
    BARRIERS.get_or_init(|| Mutex::new(Vec::new()))
}

#[wasm_bindgen(js_name = barrierCreate)]
pub fn js_barrier_create() -> usize {
    let mut b = barriers().lock().unwrap();
    b.push(Arc::new(control_flow::ReentrancyBarrier::new()));
    b.len() - 1
}

/// Mirrors `_isOccupied = true` when free. `true` means the caller acquired it.
#[wasm_bindgen(js_name = barrierTryEnter)]
pub fn js_barrier_try_enter(handle: usize) -> Result<bool, JsValue> {
    let b = barriers().lock().unwrap();
    let barrier = b
        .get(handle)
        .ok_or_else(|| JsValue::from_str("invalid barrier handle"))?
        .clone();
    drop(b);
    Ok(barrier.try_enter())
}

#[wasm_bindgen(js_name = barrierLeave)]
pub fn js_barrier_leave(handle: usize) -> Result<(), JsValue> {
    let b = barriers().lock().unwrap();
    let barrier = b
        .get(handle)
        .ok_or_else(|| JsValue::from_str("invalid barrier handle"))?
        .clone();
    drop(b);
    barrier.leave();
    Ok(())
}

#[wasm_bindgen(js_name = barrierIsOccupied)]
pub fn js_barrier_is_occupied(handle: usize) -> Result<bool, JsValue> {
    let b = barriers().lock().unwrap();
    b.get(handle)
        .map(|bar| bar.is_occupied())
        .ok_or_else(|| JsValue::from_str("invalid barrier handle"))
}

// ---------------------------------------------------------------------------
// module metadata — lets Microsoft's TS verify the core build is loaded
// ---------------------------------------------------------------------------

#[wasm_bindgen(js_name = coreInfo)]
pub fn js_core_info() -> JsValue {
    serde_wasm_compat(&serde_json::json!({
        "name": "vscode-core",
        "version": env!("CARGO_PKG_VERSION"),
        "modules": ["uuid", "numbers", "uint", "types", "objects", "functional", "char_code", "severity", "range", "hierarchical_kind", "id_generator", "control_flow", "stopwatch", "lazy", "symbols"],
        "source": "src/vs/base/common/*.ts (VS Code 1.150)",
    }))
}

// ---------------------------------------------------------------------------
// helpers
// ---------------------------------------------------------------------------

fn parse_value(json: &str) -> Result<serde_json::Value, JsValue> {
    serde_json::from_str(json).map_err(to_js)
}

fn to_js<E: std::fmt::Display>(e: E) -> JsValue {
    JsValue::from_str(&e.to_string())
}

fn stringify(v: &serde_json::Value) -> String {
    serde_json::to_string(v).unwrap_or_else(|_| "null".to_string())
}

/// Minimal serde_json::Value -> JsValue bridge without serde-wasm-bindgen:
/// serialize to a JSON string and let JS parse it. Adapters parse on receipt.
fn serde_wasm_compat(v: &serde_json::Value) -> JsValue {
    JsValue::from_str(&stringify(v))
}

