//! vscode-core: Rust translations of VS Code's core source files.
//!
//! The module tree mirrors `src/vs/...` from VS Code 1.150 so each Rust file
//! can be checked against its TypeScript original.

pub mod vs;

pub use vs::base::common as common;
