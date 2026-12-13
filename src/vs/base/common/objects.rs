// Copyright (c) Microsoft Corporation. All rights reserved.
// Licensed under the MIT License. See License.txt in the project root for license information.
//
// Ported from src/vs/base/common/objects.ts (VS Code 1.150).
// JS object payloads are represented by serde_json::Value. Values are immutable
// in Rust, so `deepFreeze` is a no-op and `safeStringify` cannot see cycles.

use super::types::{is_object, is_typed_array, is_undefined_or_null};
use serde_json::{Map, Value};
use std::collections::HashSet;

pub fn deep_clone(value: &Value) -> Value {
    value.clone()
}

pub fn deep_freeze(value: Value) -> Value {
    value
}

pub fn clone_and_change(
    value: &Value,
    changer: impl Fn(&Value) -> Option<Value>,
) -> Value {
    let mut seen = HashSet::new();
    clone_and_change_impl(value, &changer, &mut seen)
}

fn clone_and_change_impl(
    value: &Value,
    changer: &impl Fn(&Value) -> Option<Value>,
    seen: &mut HashSet<usize>,
) -> Value {
    if is_undefined_or_null(Some(value)) {
        return Value::Null;
    }
    if let Some(changed) = changer(value) {
        return changed;
    }
    match value {
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| clone_and_change_impl(item, changer, seen))
                .collect(),
        ),
        Value::Object(map) => {
            let address = value as *const Value as usize;
            if !seen.insert(address) {
                panic!("Cannot clone recursive data-structure");
            }
            let mut result = Map::new();
            for (key, item) in map {
                result.insert(key.clone(), clone_and_change_impl(item, changer, seen));
            }
            seen.remove(&address);
            Value::Object(result)
        }
        _ => value.clone(),
    }
}

/// Copies properties of `source` into `destination`. Defaults to overwriting.
pub fn mixin(destination: &mut Value, source: &Value, overwrite: bool) -> Value {
    if !is_object(destination) {
        *destination = source.clone();
        return destination.clone();
    }
    let Value::Object(source_map) = source else {
        return destination.clone();
    };
    let keys: Vec<String> = source_map.keys().cloned().collect();
    for key in keys {
        let source_value = source_map.get(&key).cloned().unwrap_or(Value::Null);
        let Value::Object(destination_map) = &mut *destination else {
            break;
        };
        if let Some(existing) = destination_map.get_mut(&key) {
            if overwrite {
                if is_object(existing) && is_object(&source_value) {
                    mixin(existing, &source_value, overwrite);
                } else {
                    *existing = source_value;
                }
            }
        } else {
            destination_map.insert(key, source_value);
        }
    }
    destination.clone()
}

/// Structural equality matching the JS implementation in objects.ts.
pub fn equals(one: &Value, other: &Value) -> bool {
    if one == other {
        return true;
    }
    if one.is_null() || other.is_null() {
        return false;
    }
    match (one, other) {
        (Value::Array(one_items), Value::Array(other_items)) => {
            one_items.len() == other_items.len()
                && one_items
                    .iter()
                    .zip(other_items.iter())
                    .all(|(a, b)| equals(a, b))
        }
        (Value::Array(_), _) | (_, Value::Array(_)) => false,
        (Value::Object(one_map), Value::Object(other_map)) => {
            let mut one_keys: Vec<&String> = one_map.keys().collect();
            let mut other_keys: Vec<&String> = other_map.keys().collect();
            one_keys.sort();
            other_keys.sort();
            if one_keys != other_keys {
                return false;
            }
            one_keys
                .iter()
                .all(|key| equals(&one_map[*key], &other_map[*key]))
        }
        _ => false,
    }
}

/// JSON.stringify with a replacer that breaks circular references. Values in
/// Rust cannot contain cycles, so this is plain serialization.
pub fn safe_stringify(value: &Value) -> String {
    serde_json::to_string(value).unwrap_or_default()
}

/// Like stringify, but with deterministically sorted object keys.
pub fn stable_stringify(value: &Value) -> String {
    stable_stringify_impl(value)
}

fn stable_stringify_impl(value: &Value) -> String {
    match value {
        Value::Null => "null".to_string(),
        Value::Bool(boolean) => boolean.to_string(),
        Value::Number(number) => number.to_string(),
        Value::String(string) => serde_json::to_string(string).unwrap_or_default(),
        Value::Array(items) => {
            let parts: Vec<String> = items.iter().map(stable_stringify_impl).collect();
            format!("[{}]", parts.join(","))
        }
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            let parts: Vec<String> = keys
                .iter()
                .map(|key| {
                    format!(
                        "{}:{}",
                        serde_json::to_string(key).unwrap_or_default(),
                        stable_stringify_impl(&map[*key])
                    )
                })
                .collect();
            format!("{{{}}}", parts.join(","))
        }
    }
}

/// Returns an object with keys whose values differ from `base`.
pub fn distinct(base: &Value, target: &Value) -> Value {
    let mut result = Map::new();
    let (Some(base_map), Some(target_map)) = (base.as_object(), target.as_object()) else {
        return Value::Object(result);
    };
    for (key, target_value) in target_map {
        let base_value = base_map.get(key).unwrap_or(&Value::Null);
        if !equals(base_value, target_value) {
            result.insert(key.clone(), target_value.clone());
        }
    }
    Value::Object(result)
}

pub fn get_case_insensitive(target: &Value, key: &str) -> Option<Value> {
    let map = target.as_object()?;
    let lowercase = key.to_ascii_lowercase();
    if let Some(equivalent) = map
        .keys()
        .find(|candidate| candidate.to_ascii_lowercase() == lowercase)
    {
        return map.get(equivalent).cloned();
    }
    map.get(key).cloned()
}

pub fn filter(
    object: &Value,
    predicate: impl Fn(&str, &Value) -> bool,
) -> Value {
    let mut result = Map::new();
    if let Some(map) = object.as_object() {
        for (key, value) in map {
            if predicate(key, value) {
                result.insert(key.clone(), value.clone());
            }
        }
    }
    Value::Object(result)
}

pub fn map_values(
    object: &Value,
    transform: impl Fn(&Value, &str) -> Value,
) -> Value {
    let mut result = Map::new();
    if let Some(map) = object.as_object() {
        for (key, value) in map {
            result.insert(key.clone(), transform(value, key));
        }
    }
    Value::Object(result)
}

/// Kept for parity with the TS import used by other translated modules.
pub fn is_typed_array_value(value: &Value) -> bool {
    is_typed_array(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn clone_and_change_recurses() {
        let value = json!({"a": [1, 2], "b": {"c": 3}});
        let result = clone_and_change(&value, |item| {
            if item == &json!(2) { Some(json!(20)) } else { None }
        });
        assert_eq!(result, json!({"a": [1, 20], "b": {"c": 3}}));
    }

    #[test]
    fn mixin_and_distinct() {
        let mut destination = json!({"a": {"x": 1}, "b": 2});
        mixin(&mut destination, &json!({"a": {"y": 3}, "b": 4}), true);
        assert_eq!(destination, json!({"a": {"x": 1, "y": 3}, "b": 4}));

        let diff = distinct(&json!({"a": 1, "b": 2}), &json!({"a": 1, "b": 3, "c": 4}));
        assert_eq!(diff, json!({"b": 3, "c": 4}));
    }

    #[test]
    fn equality_and_stringify() {
        assert!(equals(&json!({"b": 2, "a": [1, 2]}), &json!({"a": [1, 2], "b": 2})));
        assert!(!equals(&json!([1, 2]), &json!({"0": 1, "1": 2})));
        assert_eq!(
            stable_stringify(&json!({"b": 2, "a": {"d": 4, "c": 3}})),
            "{\"a\":{\"c\":3,\"d\":4},\"b\":2}"
        );
    }

    #[test]
    fn case_insensitive_and_filter() {
        let value = json!({"SomeKey": 1, "other": 2});
        assert_eq!(get_case_insensitive(&value, "somekey"), Some(json!(1)));
        let filtered = filter(&value, |key, _| key == "other");
        assert_eq!(filtered, json!({"other": 2}));
    }
}
