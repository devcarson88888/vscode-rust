// Copyright (c) Microsoft Corporation. All rights reserved.
// Licensed under the MIT License. See License.txt in the project root for license information.
//
// Ported from src/vs/base/common/hierarchicalKind.ts (VS Code 1.150).

/// Port of the `HierarchicalKind` class: dot-separated hierarchical identifiers.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct HierarchicalKind {
    pub value: String,
}

impl HierarchicalKind {
    pub const SEP: &'static str = ".";

    /// Special kind that matches nothing (`@@none@@`).
    pub fn none() -> Self {
        Self { value: "@@none@@".to_string() }
    }

    /// Empty kind, which contains everything.
    pub fn empty() -> Self {
        Self { value: String::new() }
    }

    pub fn new(value: impl Into<String>) -> Self {
        Self { value: value.into() }
    }

    pub fn equals(&self, other: &HierarchicalKind) -> bool {
        self.value == other.value
    }

    /// `this.equals(other) || this.value === '' || other.value.startsWith(this.value + '.')`
    pub fn contains(&self, other: &HierarchicalKind) -> bool {
        self.equals(other)
            || self.value.is_empty()
            || other.value.starts_with(&format!("{}{}", self.value, Self::SEP))
    }

    pub fn intersects(&self, other: &HierarchicalKind) -> bool {
        self.contains(other) || other.contains(self)
    }

    /// `new HierarchicalKind((this.value ? [this.value, ...parts] : parts).join('.'))`
    pub fn append(&self, parts: &[&str]) -> Self {
        let mut values: Vec<String> = Vec::new();
        if !self.value.is_empty() {
            values.push(self.value.clone());
        }
        values.extend(parts.iter().map(|p| (*p).to_string()));
        Self { value: values.join(Self::SEP) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contains() {
        let a = HierarchicalKind::new("test.foo");
        assert!(a.contains(&HierarchicalKind::new("test.foo")));
        assert!(a.contains(&HierarchicalKind::new("test.foo.bar")));
        assert!(!a.contains(&HierarchicalKind::new("test.foobar")));
        assert!(HierarchicalKind::empty().contains(&a));
    }

    #[test]
    fn intersects() {
        let a = HierarchicalKind::new("test.foo");
        assert!(a.intersects(&HierarchicalKind::new("test.foo.bar")));
        assert!(a.intersects(&HierarchicalKind::new("test")));
        assert!(!a.intersects(&HierarchicalKind::new("other.foo")));
    }

    #[test]
    fn append_parts() {
        assert_eq!(HierarchicalKind::empty().append(&["a", "b"]).value, "a.b");
        assert_eq!(HierarchicalKind::new("a").append(&["b", "c"]).value, "a.b.c");
    }
}
