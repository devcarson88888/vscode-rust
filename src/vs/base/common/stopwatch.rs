// Copyright (c) Microsoft Corporation. All rights reserved.
// Licensed under the MIT License. See License.txt in the project root for license information.
//
// Ported from src/vs/base/common/stopwatch.ts (VS Code 1.150).
// The clock (`performance.now` / `Date.now`) is injected by the host because
// the core crate owns no host environment, matching the other ports.

pub type NowFn = dyn Fn() -> f64;

/// Port of the `StopWatch` class.
pub struct StopWatch {
    start_time: f64,
    stop_time: f64,
    now: Box<NowFn>,
}

impl StopWatch {
    /// Port of `StopWatch.create`. `high_resolution == false` selects Date.now;
    /// the caller supplies the corresponding clock function.
    pub fn create(now: Box<NowFn>) -> StopWatch {
        StopWatch::new(now)
    }

    pub fn new(now: Box<NowFn>) -> StopWatch {
        let start = now();
        StopWatch { start_time: start, stop_time: -1.0, now }
    }

    pub fn stop(&mut self) {
        self.stop_time = (self.now)();
    }

    pub fn reset(&mut self) {
        self.start_time = (self.now)();
        self.stop_time = -1.0;
    }

    pub fn elapsed(&self) -> f64 {
        if self.stop_time != -1.0 {
            return self.stop_time - self.start_time;
        }
        (self.now)() - self.start_time
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

    #[test]
    fn elapsed_uses_injected_clock() {
        let t = Rc::new(Cell::new(100.0));
        let clock: Box<NowFn> = Box::new({
            let t = Rc::clone(&t);
            move || t.get()
        });
        let mut sw = StopWatch::new(clock);
        t.set(150.0);
        assert_eq!(sw.elapsed(), 50.0);
        t.set(175.0);
        sw.stop();
        t.set(999.0);
        assert_eq!(sw.elapsed(), 75.0); // frozen at stop time
        sw.reset();
        assert_eq!(sw.elapsed(), 0.0);
    }
}
