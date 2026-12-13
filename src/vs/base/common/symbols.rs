// Copyright (c) Microsoft Corporation. All rights reserved.
// Licensed under the MIT License. See License.txt in the project root for license information.
//
// Ported from src/vs/base/common/symbols.ts (VS Code 1.150).
// JS `Symbol('MicrotaskDelay')` is a unique identity token. In Rust a
// zero-sized marker type carries the same role: a value that callers can pass
// to defer using a microtask, with no meaningful payload.

/// Marker equivalent of `Symbol('MicrotaskDelay')`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MicrotaskDelay;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marker_is_distinct_value() {
        assert_eq!(MicrotaskDelay, MicrotaskDelay);
    }
}
