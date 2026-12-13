# Rust core + Microsoft's VS Code TypeScript UI

This repo does **not** ship a custom UI. The UI is Microsoft's own VS Code
TypeScript source at `C:\vscode-1.150.0\src\vs` (workbench, editor, browser).
The Rust core is the translation of that source's `base/common` layer. This
document explains how the two connect.

## How it works

```
Microsoft VS Code TS UI  (C:\vscode-1.150.0\src\vs\...)
        │  imports from base/common/uuid.ts, numbers.ts, ...
        ▼
ts-adapters/vs/base/common/*.ts     <- drop-in modules with the SAME export names
        │  call
        ▼
wasm/vscode_core.js  +  vscode_core_bg.wasm   <- wasm-bindgen glue
        │  calls
        ▼
src/vs/base/common/*.rs  (vscode-core, the faithful Rust translation)
```

- `src/vs/base/common/*.rs` — the Rust port. Pure, no UI, no host APIs.
- `crates/core-wasm/` — thin `wasm-bindgen` adapter. Exports the ported functions
  under Microsoft's names (`isUUID`, `generateUuid`, `clamp`, `equals`, ...).
  No core logic lives here; values cross the boundary as JSON strings.
- `wasm/` — generated JS glue + `.wasm` binary + `.d.ts` declarations.
- `ts-adapters/core.ts` — one-time `initCore()` plus wrappers matching the exact
  signatures Microsoft's code imports.
- `ts-adapters/vs/base/common/*.ts` — path-mirrored modules. Import these in
  place of the originals and Microsoft's UI calls the Rust core transparently.

## Pointing Microsoft's UI at the Rust core

The adapters mirror the real module paths. To swap a module, change the import
in the VS Code source, e.g. in `C:\vscode-1.150.0`:

```ts
// before (Microsoft's TS implementation)
import { isUUID, generateUuid } from '../../../base/common/uuid.js';
// after (Rust core via WASM)
import { isUUID, generateUuid } from '<repo>/ts-adapters/vs/base/common/uuid.js';
```

Then call `await initCore()` once during workbench startup (before any ported
function runs), e.g. at the top of `src/vs/code/browser/workbench/workbench.ts`.

Currently adapted modules:

| Microsoft source | Adapter | Rust core |
| --- | --- | --- |
| `base/common/uuid.ts` | `ts-adapters/vs/base/common/uuid.ts` | `uuid.rs` |
| `base/common/numbers.ts` | `.../numbers.ts` | `numbers.rs` |
| `base/common/uint.ts` | `.../uint.ts` | `uint.rs` |
| `base/common/types.ts` | `.../types.ts` | `types.rs` |
| `base/common/objects.ts` | `.../objects.ts` | `objects.rs` |
| `base/common/charCode.ts` | `.../charCode.ts` | `char_code.rs` |

`functional.rs`, `errors.rs` and `assert.rs` are ported but await adapters once
needed by the UI paths being wired.

## Building the WASM bridge

```bash
rustup target add wasm32-unknown-unknown
cargo build -p vscode-core-wasm --target wasm32-unknown-unknown --release
# wasm-bindgen CLI (prebuilt binary; this machine lacks gcc for cargo install):
curl -LO https://github.com/wasm-bindgen/wasm-bindgen/releases/download/0.2.130/wasm-bindgen-0.2.130-x86_64-pc-windows-msvc.tar.gz
tar -xzf wasm-bindgen-0.2.130-x86_64-pc-windows-msvc.tar.gz
./wasm-bindgen-0.2.130-x86_64-pc-windows-msvc/wasm-bindgen.exe \
  target/wasm32-unknown-unknown/release/vscode_core_wasm.wasm \
  --out-dir wasm --target web --out-name vscode_core
```

Keep the `wasm-bindgen` **CLI version equal to the crate version** (0.2.130).

## Fidelity

`.paritycheck/` runs the ported functions against function bodies copied
verbatim from VS Code 1.150's TypeScript source:

```bash
cd .paritycheck && npm install && ./node_modules/.bin/tsc ms.ts --target es2020 --module es2022 --moduleResolution node && node run.mjs
```

Current result: **58 passed, 0 failed** (clamp, formatTokenCount, rot, toUint8,
toUint32, isUUID, deepClone, equals, stableStringify).

Known deviations (documented, not bugs):
- `undefined` cannot cross a JSON boundary; adapters map it to `null`.
- Randomness (`generateUuid`, `randomChance`) is injected by the JS host
  (`crypto.getRandomValues` / `Math.random`), matching Microsoft's WebCrypto
  usage and keeping the Rust core deterministic and pure.
- The parity check exposed a real port bug in `toUint32`: Microsoft's `v | 0`
  yields signed `-1` for `4294967295` while out-of-range clamps to
  `4294967295`. The Rust function returns `f64` to model JS `number` exactly.

## Live demonstration

`demo/` is a **verification harness, not a replacement editor UI**. It loads:

- the real Microsoft TypeScript source from `C:/vscode-1.150.0/src/vs/base/common/*.ts`,
  compiled verbatim to JS with `tsc` into `demo/build/` (copies in `demo/ms-src/`), and
- the translated Rust core compiled to WASM (`demo/site/vscode_core_bg.wasm`),

then feeds the same inputs to both and compares the results in the browser. The
comparison is order-insensitive for object keys (serde_json sorts keys; JS keeps
insertion order), which is the correct semantic comparison.

Run it:

```bash
cd demo/site && python3 -m http.server 3141 --bind 127.0.0.1
# open http://127.0.0.1:3141
```

Current result: **74 / 74 checks identical** across clamp, formatTokenCount, rot,
toUint8, toUint32, isUUID, UUID generation, stableStringify, deepClone, equals,
mixin, isString, isObject and isNumber.

## Batch 2 — additional core modules (2026-12-13)

Eight more `base/common` leaf modules were ported to Rust with native unit
tests: `controlFlow`, `hierarchicalKind`, `idGenerator`, `lazy`, `range`,
`severity`, `stopwatch`, `symbols`. Host-bound pieces (`lazy` executors,
`stopwatch` clock, `symbols` identity token) stay as native Rust ports because
they carry no meaningful JSON/WASM value; the deterministic ones (`severity`,
`range`, `hierarchicalKind`, `idGenerator`, `controlFlow`) are exposed through
the WASM bridge and Microsoft's exact function bodies are compared in
`.paritycheck/`.

The **Node parity harness** (`.paritycheck/run.mjs`, compiled from MS source)
now reports **111 / 111 checks identical** (was 58): 53 new checks cover
severity parsing/formatting, range intersection/complement, and hierarchical
kind containment/intersection/append. The browser demo (`demo/site`) remains
at 74 checks; the extra modules are verified in the Node harness.

`bridge/range.rs-backed.js` is wired into the running editor: the `Range`
namespace runs integer inputs in the Rust core (`Range.intersect`,
`isEmpty`, `intersects`, `relativeComplement` — a list-rendering hot path),
falling back to the MS original for non-integer values. `bridge/wire.mjs`
now regenerates the `*-ms.js` fallbacks automatically.
