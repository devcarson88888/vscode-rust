// Copyright (c) Microsoft Corporation. All rights reserved.
// Licensed under the MIT License. See License.txt in the project root for license information.
//
// Ported from src/vs/base/common/types.ts (VS Code 1.150).
// `unknown`/`any` is represented by serde_json::Value. Rust has no `undefined`,
// so `Option::None` + JSON Null together cover the JS `undefined | null` case.

use super::errors::VsError;
use serde_json::Value;

pub fn is_string(value: &Value) -> bool {
    value.is_string()
}

pub fn is_array_of(value: &Value, check: impl Fn(&Value) -> bool) -> bool {
    value.as_array().is_some_and(|items| items.iter().all(check))
}

pub fn is_string_array(value: &Value) -> bool {
    is_array_of(value, is_string)
}

/// `object` but not an array. Rust values have no RegExp/Date variants.
pub fn is_object(value: &Value) -> bool {
    value.is_object()
}

/// Approximation: typed arrays are object payloads with `byteLength` and `length`.
pub fn is_typed_array(value: &Value) -> bool {
    value.is_object()
        && value.get("byteLength").is_some_and(Value::is_number)
        && value.get("length").is_some_and(Value::is_number)
}

/// JSON numbers are always finite, so NaN is excluded by construction.
pub fn is_number(value: &Value) -> bool {
    value.is_number()
}

/// Arrays and strings are iterable in JS.
pub fn is_iterable(value: &Value) -> bool {
    value.is_array() || value.is_string()
}

pub fn is_async_iterable(_value: &Value) -> bool {
    false
}

pub fn is_boolean(value: &Value) -> bool {
    value.is_boolean()
}

/// No JS `undefined` exists; this always returns false.
pub fn is_undefined(_value: Option<&Value>) -> bool {
    false
}

pub fn is_null(value: Option<&Value>) -> bool {
    matches!(value, Some(Value::Null) | None)
}

pub fn is_undefined_or_null(value: Option<&Value>) -> bool {
    is_undefined(value) || is_null(value)
}

pub fn is_defined(value: Option<&Value>) -> bool {
    !is_undefined_or_null(value)
}

pub fn assert_type(condition: bool, type_name: Option<&str>) -> Result<(), VsError> {
    if !condition {
        return Err(VsError::new(format!(
            "argument does not match type: {}",
            type_name.unwrap_or("unknown")
        )));
    }
    Ok(())
}

pub fn assert_returns_defined<T>(value: Option<T>, index: usize) -> Result<T, VsError> {
    value.ok_or_else(|| {
        VsError::new(format!(
            "Assertion Failed: argument at index {} is undefined or null",
            index
        ))
    })
}

pub fn assert_defined<T>(value: Option<T>, error: &str) -> Result<T, VsError> {
    value.ok_or_else(|| VsError::new(error))
}

pub fn assert_returns_all_defined<T>(values: Vec<Option<T>>) -> Result<Vec<T>, VsError> {
    values
        .into_iter()
        .enumerate()
        .map(|(index, value)| assert_returns_defined(value, index))
        .collect()
}

pub fn is_one_of<T: PartialEq>(value: &T, valid_values: &[T]) -> bool {
    valid_values.contains(value)
}

pub fn is_empty_object(value: &Value) -> bool {
    match value {
        Value::Object(map) => map.is_empty(),
        _ => false,
    }
}

/// There are no function values in serde_json::Value; kept for API parity.
pub fn is_function(_value: &Value) -> bool {
    false
}

pub fn are_functions(values: &[Value]) -> bool {
    !values.is_empty() && values.iter().all(is_function)
}

pub fn validate_constraint(argument: &Value, constraint: &str) -> Result<(), VsError> {
    let matches = match constraint {
        "string" => argument.is_string(),
        "number" => argument.is_number(),
        "boolean" => argument.is_boolean(),
        "object" => argument.is_object(),
        _ => false,
    };
    if matches {
        Ok(())
    } else {
        Err(VsError::new(format!(
            "argument does not match constraint: typeof {}",
            constraint
        )))
    }
}

pub fn validate_constraints(args: &[Value], constraints: &[Option<&str>]) -> Result<(), VsError> {
    let length = args.len().min(constraints.len());
    for index in 0..length {
        if let Some(constraint) = constraints[index] {
            validate_constraint(&args[index], constraint)?;
        }
    }
    Ok(())
}

pub fn has_key(value: &Value, keys: &[&str]) -> bool {
    match value {
        Value::Object(map) => keys.iter().all(|key| map.contains_key(*key)),
        _ => false,
    }
}

/// Re-export so callers using the TS name `assert` find the Rust equivalent.
pub use super::assert::assert_ as assert;

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn guards() {
        assert!(is_string(&json!("x")));
        assert!(!is_number(&json!("x")));
        assert!(is_string_array(&json!(["a", "b"])));
        assert!(!is_string_array(&json!(["a", 1])));
        assert!(is_object(&json!({})));
        assert!(!is_object(&json!([])));
        assert!(is_iterable(&json!([1])));
        assert!(is_empty_object(&json!({})));
        assert!(has_key(&json!({"a": 1, "b": 2}), &["a", "b"]));
    }

    #[test]
    fn undefined_null_parity() {
        assert!(is_null(None));
        assert!(is_null(Some(&Value::Null)));
        assert!(is_undefined_or_null(None));
        assert!(is_undefined_or_null(Some(&Value::Null)));
        assert!(is_defined(Some(&json!(0))));
    }

    #[test]
    fn constraint_validation() {
        assert!(validate_constraint(&json!(1), "number").is_ok());
        assert!(validate_constraint(&json!(1), "string").is_err());
        assert_eq!(
            assert_returns_all_defined(vec![Some(1), None, Some(3)]).unwrap_err().message,
            "Assertion Failed: argument at index 1 is undefined or null"
        );
    }
}
