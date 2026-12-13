// Copyright (c) Microsoft Corporation. All rights reserved.
// Licensed under the MIT License. See License.txt in the project root for license information.
//
// Ported from src/vs/base/common/functional.ts (VS Code 1.150).

/// Given a function, returns a wrapper that calls it only once and caches
/// the result. The optional callback runs after the first invocation.
pub struct SingleCallFunction<F, R> {
    function: Option<F>,
    result: Option<R>,
    fn_did_run_callback: Option<Box<dyn Fn() + Send + Sync>>,
}

impl<F, R> SingleCallFunction<F, R>
where
    F: Fn() -> R,
    R: Clone,
{
    pub fn new(function: F, fn_did_run_callback: Option<Box<dyn Fn() + Send + Sync>>) -> Self {
        Self {
            function: Some(function),
            result: None,
            fn_did_run_callback,
        }
    }

    pub fn call(&mut self) -> R {
        if let Some(result) = &self.result {
            return result.clone();
        }
        let function = self.function.take().expect("function was already consumed");
        let result = function();
        self.result = Some(result.clone());
        if let Some(callback) = self.fn_did_run_callback.take() {
            callback();
        }
        result
    }

    pub fn did_run(&self) -> bool {
        self.result.is_some()
    }
}

/// Free-function form of `createSingleCallFunction`.
pub fn create_single_call_function<F, R>(function: F) -> SingleCallFunction<F, R>
where
    F: Fn() -> R,
    R: Clone,
{
    SingleCallFunction::new(function, None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    #[test]
    fn calls_once() {
        let count = Arc::new(AtomicUsize::new(0));
        let counter = count.clone();
        let mut function = SingleCallFunction::new(move || {
            counter.fetch_add(1, Ordering::SeqCst);
            42
        }, None);
        assert_eq!(function.call(), 42);
        assert_eq!(function.call(), 42);
        assert_eq!(count.load(Ordering::SeqCst), 1);
        assert!(function.did_run());
    }

    #[test]
    fn callback_runs_after_call() {
        let flag = Arc::new(AtomicUsize::new(0));
        let observer = flag.clone();
        let callback: Box<dyn Fn() + Send + Sync> = Box::new(move || {
            observer.fetch_add(1, Ordering::SeqCst);
        });
        let mut function = SingleCallFunction::new(|| 1, Some(callback));
        function.call();
        function.call();
        assert_eq!(flag.load(Ordering::SeqCst), 1);
    }
}
