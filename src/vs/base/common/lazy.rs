// Copyright (c) Microsoft Corporation. All rights reserved.
// Licensed under the MIT License. See License.txt in the project root for license information.
//
// Ported from src/vs/base/common/lazy.ts (VS Code 1.150).
// State machine Uninitialized -> Running -> Completed matches the TS version;
// the executor is FnOnce so it runs once. Thrown JS errors are held as String.

use super::errors::VsError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LazyValueState {
    Uninitialized,
    Running,
    Completed,
}

/// Port of the `Lazy<T>` class. Values resolve at most once and exceptions are
/// re-thrown on every access, matching the TypeScript implementation.
pub struct Lazy<T> {
    state: LazyValueState,
    value: Option<T>,
    error: Option<VsError>,
    executor: Option<Box<dyn FnOnce() -> Result<T, VsError>>>,
}

impl<T: 'static> Lazy<T> {
    pub fn new(executor: impl FnOnce() -> T + 'static) -> Self {
        // Wrap a non-throwing JS executor; errors are modelled separately.
        let boxed: Box<dyn FnOnce() -> T> = Box::new(executor);
        Lazy {
            state: LazyValueState::Uninitialized,
            value: None,
            error: None,
            // Adapt a non-throwing closure into the fallible executor shape.
            executor: Some(Box::new(move || Ok(boxed()))),
        }
    }

    /// Creates a Lazy whose executor may fail with a VsError.
    pub fn new_fallible(executor: impl FnOnce() -> Result<T, VsError> + 'static) -> Self {
        Lazy {
            state: LazyValueState::Uninitialized,
            value: None,
            error: None,
            executor: Some(Box::new(executor)),
        }
    }

    /// `hasValue`: true once the lazy value has been resolved.
    pub fn has_value(&self) -> bool {
        self.state == LazyValueState::Completed && self.error.is_none()
    }

    /// `value`: force evaluation; re-throws stored errors.
    pub fn value(&mut self) -> Result<&T, VsError> {
        if self.state == LazyValueState::Uninitialized {
            self.state = LazyValueState::Running;
            let executor = self.executor.take().expect("lazy executor missing");
            match executor() {
                Ok(v) => self.value = Some(v),
                Err(e) => self.error = Some(e),
            }
            self.state = LazyValueState::Completed;
        } else if self.state == LazyValueState::Running {
            return Err(VsError::new(
                "Cannot read the value of a lazy that is being initialized",
            ));
        }
        if let Some(err) = &self.error {
            return Err(err.clone());
        }
        self.value.as_ref().ok_or_else(|| VsError::new("Lazy value is not available"))
    }

    /// `rawValue`: get the value without forcing evaluation.
    pub fn raw_value(&self) -> Option<&T> {
        self.value.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

    #[test]
    fn evaluates_once() {
        let calls = Rc::new(Cell::new(0));
        let c = Rc::clone(&calls);
        let mut lazy = Lazy::new(move || {
            c.set(c.get() + 1);
            42
        });
        assert!(!lazy.has_value());
        assert_eq!(lazy.raw_value(), None);
        assert_eq!(*lazy.value().unwrap(), 42);
        assert!(lazy.has_value());
        assert_eq!(*lazy.value().unwrap(), 42);
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn fallible_executor_error_is_remembered() {
        let mut lazy = Lazy::new_fallible(|| -> Result<i32, VsError> {
            Err(VsError::new("boom"))
        });
        assert!(lazy.value().is_err());
        assert!(lazy.value().is_err()); // re-throws the stored error
        assert!(!lazy.has_value());
    }
}
