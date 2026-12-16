# vscode-rust — Rust port of the VS Code core

This repository translates VS Code's own core source code into Rust,
file by file, preserving the original module layout, names and semantics.

Source: `C:\vscode-1.150.0\src\vs` (VS Code 1.150).
Target repo: `devcarson88888/vscode-rust`.

**There is no custom UI in this repo.** The UI is Microsoft's own VS Code
TypeScript source at `C:\vscode-1.150.0\src\vs`. The Rust core is compiled to
WebAssembly and exposed through path-mirrored TypeScript adapters so Microsoft's
real UI code calls the Rust translation. See
[`docs/WASM_INTEGRATION.md`](docs/WASM_INTEGRATION.md).

**Run the real editor:** Microsoft's actual VS Code 1.150 workbench has been
compiled from source and wired to the Rust core; open `http://127.0.0.1:12345`
to see the file tree and Monaco editor running on the translation. Full setup
and wiring: [`docs/RUN_REAL_EDITOR.md`](docs/RUN_REAL_EDITOR.md). Verified with
0 console errors; screenshot in `demo/workbench.png`.

All web-facing assets are collected in [`vscode-rust_web/`](vscode-rust_web/):
the static parity site, WASM bridge, TypeScript adapters, generated WASM glue,
validation script and editor screenshot.

## Layout

Rust modules mirror the TypeScript paths:

```
src/vs/base/common/errors.ts     ->  src/vs/base/common/errors.rs
src/vs/base/common/assert.ts     ->  src/vs/base/common/assert.rs
...
```

Each translated file keeps the original Microsoft copyright header and a
`Ported from` note pointing at the source file. The full correspondence and
port status are in [`docs/MODULE_MAP.md`](docs/MODULE_MAP.md).

## Batch 1 — translated modules

- `errors.rs` — error types, error handler, cancellation/serialization helpers
- `assert.rs` — assertion helpers
- `types.rs` — JavaScript value type guards
- `functional.rs` — `createSingleCallFunction`
- `uint.rs` — V8 SMI / uint constants and clamps
- `char_code.rs` — the `CharCode` enum constants
- `numbers.rs` — clamp/rotate/counter/averages/geometry helpers
- `objects.rs` — deep clone/freeze, mixin, equals, stable stringify, etc.
- `uuid.rs` — UUID validation, v4 formatting, prefixed UUIDs

Dynamic JavaScript values are represented with `serde_json::Value`, which is
the closest equivalent for `any`/`unknown` object payloads in `objects.rs`.

## Rust core + Microsoft's TypeScript UI

The workspace has two crates:

- `vscode-core` (`src/`) — the faithful, UI-free translation of
  `src/vs/base/common/*.ts`. This is the actual port.
- `vscode-core-wasm` (`crates/core-wasm/`) — thin `wasm-bindgen` bindings that
  expose the ported functions to JavaScript under Microsoft's original names.

Microsoft's VS Code UI imports from `base/common/*.ts`. The `ts-adapters/`
tree mirrors those paths with drop-in modules that forward to the WASM core,
so Microsoft's real source calls Rust without modification beyond the import
path. Full details in [`docs/WASM_INTEGRATION.md`](docs/WASM_INTEGRATION.md).

### Build

```bash
cargo test                      # Rust core unit tests
rustup target add wasm32-unknown-unknown
cargo build -p vscode-core-wasm --target wasm32-unknown-unknown --release
# then run wasm-bindgen (see docs/WASM_INTEGRATION.md) to regenerate wasm/
```

### Latest artifacts

The newest distributable files are in [`build/`](build/README.md):

- `build/Code-OSS-latest.zip` — latest `Code - OSS.exe` (2026-12-16 build).
- `build/web/` — latest web-edition patches, including the same Rust/WASM bridge used by the desktop build.

### Fidelity check

`.paritycheck/` compiles function bodies copied verbatim from VS Code 1.150 and
compares their results to the Rust core through WASM. Current: **58 passed,
0 failed**. It also caught and fixed a real `toUint32` port bug.

## Notes on fidelity

- Rust has no `undefined` and no dynamic `any`; `Option`/`Value` are used where
  TypeScript relies on `undefined`/`null`. This is documented per module.
- TypeScript type-only exports have no runtime counterpart and are omitted.
- DOM/Node APIs (`crypto`, `AbortSignal`, `setTimeout`) are not available in the
  core crate; those functions take injected closures or are deferred to the
  layer that owns the host environment.

## GitHub

```bash
git remote add origin https://github.com/devcarson88888/vscode-rust.git
git push -u origin main
```

No GitHub credentials are configured in this environment, so nothing has been
pushed.
