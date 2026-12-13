// Copyright (c) Microsoft Corporation. All rights reserved.
// Licensed under the MIT License. See License.txt in the project root for license information.
//
// Ported from src/vs/base/common/idGenerator.ts (VS Code 1.150).

/// Port of the `IdGenerator` class. Produces sequential ids with a prefix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdGenerator {
    prefix: String,
    last_id: i64,
}

impl IdGenerator {
    pub fn new(prefix: impl Into<String>) -> Self {
        Self { prefix: prefix.into(), last_id: 0 }
    }

    /// `nextId(): prefix + (++lastId)`
    pub fn next_id(&mut self) -> String {
        self.last_id += 1;
        format!("{}{}", self.prefix, self.last_id)
    }
}

/// Port of `defaultGenerator`. TypeScript uses a module-level singleton;
/// Rust exposes a constructor so callers own the generator (no global mutable
/// state), preserving the `id#` prefix and starting counter.
pub fn default_generator() -> IdGenerator {
    IdGenerator::new("id#")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sequential_ids() {
        let mut g = IdGenerator::new("id#");
        assert_eq!(g.next_id(), "id#1");
        assert_eq!(g.next_id(), "id#2");
        assert_eq!(g.next_id(), "id#3");
    }

    #[test]
    fn default_generator_prefix() {
        let mut g = default_generator();
        assert_eq!(g.next_id(), "id#1");
    }

    #[test]
    fn empty_prefix() {
        let mut g = IdGenerator::new("");
        assert_eq!(g.next_id(), "1");
    }
}
