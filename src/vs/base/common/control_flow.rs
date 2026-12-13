// Copyright (c) Microsoft Corporation. All rights reserved.
// Licensed under the MIT License. See License.txt in the project root for license information.
//
// Ported from src/vs/base/common/controlFlow.ts (VS Code 1.150).
// `BugIndicatingError` is represented as errors::VsError with that name.
// The occupancy flag uses `AtomicBool` so the barrier is Sync and can be
// shared across a WASM/JS bridge; behavior is identical to the JS boolean.

use super::errors::VsError;
use std::sync::atomic::{AtomicBool, Ordering};

/// Port of the `ReentrancyBarrier` class. Prevents re-entrant code.
#[derive(Debug, Default)]
pub struct ReentrancyBarrier {
    is_occupied: AtomicBool,
}

impl ReentrancyBarrier {
    pub fn new() -> Self {
        Self { is_occupied: AtomicBool::new(false) }
    }

    /// Mark the barrier occupied if it is free. Returns `true` if it was free
    /// (i.e. the caller now owns the barrier) — mirrors `_isOccupied = true`.
    pub fn try_enter(&self) -> bool {
        !self.is_occupied.swap(true, Ordering::SeqCst)
    }

    /// Release the barrier.
    pub fn leave(&self) {
        self.is_occupied.store(false, Ordering::SeqCst);
    }

    /// Calls `runner` if the barrier is not occupied; otherwise skips it.
    /// Returns `true` if the runner was invoked.
    pub fn run_exclusively_or_skip<F: FnOnce()>(&self, runner: F) -> bool {
        if !self.try_enter() {
            return false;
        }
        runner();
        self.leave();
        true
    }

    /// Calls `runner`. If occupied, returns a `BugIndicatingError` (matching the
    /// JS throw). Returns `Ok(true)` when the runner was invoked.
    pub fn run_exclusively_or_throw<F: FnOnce()>(&self, runner: F) -> Result<bool, VsError> {
        if !self.try_enter() {
            return Err(VsError::with_name(
                "BugIndicatingError",
                "ReentrancyBarrier: reentrant call detected!",
            ));
        }
        runner();
        self.leave();
        Ok(true)
    }

    pub fn is_occupied(&self) -> bool {
        self.is_occupied.load(Ordering::SeqCst)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn run_exclusively_resets_occupancy() {
        let barrier = ReentrancyBarrier::new();
        let calls = Cell::new(0);
        let ran = barrier.run_exclusively_or_skip(|| calls.set(calls.get() + 1));
        assert!(ran);
        assert_eq!(calls.get(), 1);
        assert!(!barrier.is_occupied());
        assert!(barrier.run_exclusively_or_skip(|| calls.set(calls.get() + 1)));
        assert_eq!(calls.get(), 2);
    }

    #[test]
    fn throw_when_occupied() {
        let barrier = ReentrancyBarrier::new();
        barrier.is_occupied.store(true, Ordering::SeqCst);
        let err = barrier.run_exclusively_or_throw(|| {}).err().unwrap();
        assert_eq!(err.name, "BugIndicatingError");
        assert_eq!(err.message, "ReentrancyBarrier: reentrant call detected!");
        assert!(barrier.is_occupied()); // throw path does not run the body
    }

    #[test]
    fn try_enter_and_leave() {
        let barrier = ReentrancyBarrier::new();
        assert!(barrier.try_enter());
        assert!(barrier.is_occupied());
        assert!(!barrier.try_enter()); // reentrant entry refused
        barrier.leave();
        assert!(!barrier.is_occupied());
        assert!(barrier.try_enter());
    }
}
