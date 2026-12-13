// Copyright (c) Microsoft Corporation. All rights reserved.
// Licensed under the MIT License. See License.txt in the project root for license information.
//
// Ported from src/vs/base/common/assert.ts (VS Code 1.150).
// TypeScript's `throw` is represented by returning VsError.

use super::errors::{bug_indicating_error, on_unexpected_error, VsError};

/// Deprecated `ok` helper: throws a plain error when the value is falsy.
pub fn ok(value: bool, message: Option<&str>) -> Result<(), VsError> {
    if !value {
        return Err(VsError::new(match message {
            Some(message) => format!("Assertion failed ({})", message),
            None => "Assertion Failed".to_string(),
        }));
    }
    Ok(())
}

pub fn assert_never(message: Option<&str>) -> VsError {
    VsError::new(message.unwrap_or("Unreachable"))
}

pub fn soft_assert_never() {}

/// Asserts that a condition is truthy. Returns a `BugIndicatingError` on failure.
pub fn assert_(condition: bool, message_or_error: &str) -> Result<(), VsError> {
    if !condition {
        return Err(bug_indicating_error(Some(&format!(
            "Assertion Failed: {}",
            message_or_error
        ))));
    }
    Ok(())
}

/// Like assert, but reports through the error handler instead of throwing.
pub fn soft_assert(condition: bool, message: Option<&str>) {
    if !condition {
        let error = bug_indicating_error(Some(message.unwrap_or("Soft Assertion Failed")));
        on_unexpected_error(&error);
    }
}

/// `condition` must be side-effect free: it is evaluated twice on failure.
pub fn assert_fn(condition: impl Fn() -> bool) {
    if !condition() {
        let _ = condition();
        let error = bug_indicating_error(Some("Assertion Failed"));
        on_unexpected_error(&error);
    }
}

pub fn check_adjacent_items<T>(items: &[T], predicate: impl Fn(&T, &T) -> bool) -> bool {
    let mut index = 0;
    while index < items.len().saturating_sub(1) {
        if !predicate(&items[index], &items[index + 1]) {
            return false;
        }
        index += 1;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok_and_assert() {
        assert!(ok(true, None).is_ok());
        assert_eq!(
            ok(false, Some("x")).unwrap_err().message,
            "Assertion failed (x)"
        );
        assert!(assert_(true, "unexpected state").is_ok());
        assert_eq!(
            assert_(false, "bad").unwrap_err().message,
            "Assertion Failed: bad"
        );
    }

    #[test]
    fn adjacent_items() {
        assert!(check_adjacent_items(&[1, 2, 3], |a, b| a < b));
        assert!(!check_adjacent_items(&[1, 3, 2], |a, b| a < b));
    }
}
