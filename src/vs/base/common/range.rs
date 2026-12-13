// Copyright (c) Microsoft Corporation. All rights reserved.
// Licensed under the MIT License. See License.txt in the project root for license information.
//
// Ported from src/vs/base/common/range.ts (VS Code 1.150).

/// Port of `IRange`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IRange {
    pub start: i64,
    pub end: i64,
}

impl IRange {
    pub fn new(start: i64, end: i64) -> Self {
        Self { start, end }
    }
}

/// Intersection of two ranges, or `{ start: 0, end: 0 }` when empty.
pub fn intersect(one: IRange, other: IRange) -> IRange {
    if one.start >= other.end || other.start >= one.end {
        return IRange::new(0, 0);
    }
    let start = one.start.max(other.start);
    let end = one.end.min(other.end);
    if end - start <= 0 {
        return IRange::new(0, 0);
    }
    IRange::new(start, end)
}

pub fn is_empty(range: IRange) -> bool {
    range.end - range.start <= 0
}

pub fn intersects(one: IRange, other: IRange) -> bool {
    !is_empty(intersect(one, other))
}

/// Parts of `one` not covered by `other`.
pub fn relative_complement(one: IRange, other: IRange) -> Vec<IRange> {
    let mut result = Vec::new();
    let first = IRange::new(one.start, other.start.min(one.end));
    let second = IRange::new(other.end.max(one.start), one.end);
    if !is_empty(first) {
        result.push(first);
    }
    if !is_empty(second) {
        result.push(second);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intersection() {
        assert_eq!(intersect(IRange::new(0, 5), IRange::new(3, 8)), IRange::new(3, 5));
        assert_eq!(intersect(IRange::new(0, 5), IRange::new(5, 8)), IRange::new(0, 0));
        assert_eq!(intersect(IRange::new(0, 5), IRange::new(6, 8)), IRange::new(0, 0));
    }

    #[test]
    fn intersects_and_empty() {
        assert!(intersects(IRange::new(0, 5), IRange::new(3, 8)));
        assert!(!intersects(IRange::new(0, 5), IRange::new(5, 8)));
        assert!(is_empty(IRange::new(4, 4)));
    }

    #[test]
    fn relative_complement_parts() {
        assert_eq!(
            relative_complement(IRange::new(0, 10), IRange::new(3, 7)),
            vec![IRange::new(0, 3), IRange::new(7, 10)]
        );
        assert_eq!(
            relative_complement(IRange::new(0, 10), IRange::new(0, 10)),
            Vec::<IRange>::new()
        );
    }
}
