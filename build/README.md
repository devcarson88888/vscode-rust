# Latest build artifacts

This folder contains the newest distributable pieces pushed from the local build machine.

## Desktop build

- `Code-OSS-latest.zip` contains `Code - OSS.exe`.
- Source: `C:/Users/Administrator/Documents/VSCode-win32-x64/Code - OSS.exe`
- Source timestamp: `2026-12-16 20:09:24 +0800`
- Source size: `238,900,224` bytes
- Raw SHA-256: `757db465321dd3738776bf93f6772e0b97f0b59a5b3b97779357909ea1d94598`
- Zip size: `103,804,513` bytes (99.0 MiB, under GitHub's 100 MiB single-file limit)

The raw `.exe` is too large to commit directly to a Git repository, so it is stored as a ZIP. Extract `Code-OSS-latest.zip` and keep the executable beside the rest of the VS Code runtime files from `VSCode-win32-x64`.

### Rust/N-API runtime patch (2026-12-23)

The executable itself is unchanged; the Rust bridges and the fixes that make terminal / extensions / editor work live under `resources/app/`. Apply these two ZIPs on top of the `VSCode-win32-x64` runtime (extract at `resources/app/`):

- `Code-OSS-runtime-patch.zip` (16.02 MiB) — core patch:
  - `product.json` with `commit` set to `12b146eec627e4f882e44c3e57c5a7f7688fafd8` and all 10 integrity checksums synced. Without `commit`, `amdX.ts` (`isBuilt = Boolean(product.commit)`) loads `node_modules/` instead of `node_modules.asar`, breaking terminal, editor and extensions.
  - `out/rust/vscode_core_napi.node` (111-function Rust/N-API core), `out/rust/rust-core.js`, `vscode_core_bg.wasm`, `wasm-embedded.js`.
  - 5 patched bundles (`out/main.js`, `out/mainImpl.js`, `out/vs/platform/terminal/node/ptyHostMain.js`, `out/vs/workbench/api/node/extensionHostProcess.js`, `out/vs/workbench/workbench.desktop.main.js`) with **149 non-UI feature delegations** from TypeScript to Rust across 14 `base/common` modules: JSONC settings parsing, strings (escape/compare/truncate/UTF-16/BOM/fuzzy), path & extpath, URI percent encoding, fuzzy/substring filters, hashes, numbers, uint, UUID, platform, color, objects, JSON error messages. Each delegation has a try/catch guard so the original TS implementation acts as an exact fallback.
  - `migrate-js-to-rust.cjs` — AST-based patcher that generates the delegations from a module→function map; `parity-check.cjs` compares 37 Rust functions against their original TS implementations (37/37 match); `reapply-rust-bridge.cjs` reapplies the 4 Rust bridges after a clean rebuild.
  - Added runtime npm packages in `node_modules/`: `source-map-support`, `source-map`, `buffer-from`, `dotenv`, `supports-color@9.4.0`, `ajv`, `ajv-formats`, `utf-8-validate`.
  - Added `node_modules.asar.unpacked/` files: `node-pty/build/Release/conpty/{conpty.dll,OpenConsole.exe}`, `node-pty/lib/shared/conout.js`, `node-pty/lib/worker/conoutSocketWorker.js`, `node-pty/package.json`, and all 10 `*.wasm` files extracted from `node_modules.asar`.
- `Code-OSS-copilot-sdk-unpacked.zip` (86.65 MiB) — unpacked `@microsoft/copilot-sdk-win32-x64` matching the newer `node_modules.asar`; needed by the Copilot extension host.
- `reapply-rust-bridge.cjs` — rebuild helper that reapplies the 4 Rust bridges after a clean TypeScript rebuild and re-syncs `product.json.commit` and checksums. Override `VSCODE_REBUILD_SRC` and `VSCODE_APP_OUT` for other machines.
- `PATCH_CONTENTS.json` — exact file list of the runtime patch.

Verified on 2026-12-23: terminal PowerShell prompt, editor syntax highlighting (TextMate WASM), extension host startup, 0 `[error]` lines in `renderer.log` / `exthost.log`, 79/79 `vscode-core` Rust unit tests, 37/37 Rust-vs-TS parity checks, 111 Rust/N-API functions active in main and extensionHost, and Rust/WASM core in the renderer. UI and icon assets are unchanged.

## Web build patches

`web/` mirrors the files that were patched into the running `@vscode/test-web` editor on 2026-12-16. Copy them over the matching paths in a VS Code 1.150 source tree:

- `web/test-web/...` → `node_modules/.pnpm/@vscode+test-web@0.0.81.../node_modules/@vscode/test-web/...`
- `web/out/...` → `<vscode-source>/out/...`
- `web/resources/...` → `<vscode-source>/resources/...`

These patches keep the web edition visually aligned with the desktop edition: Dark Modern theme, classic menu bar, command center disabled, Microsoft-blue ribbon icons, and the desktop-style Getting Started titles.

The Rust/WASM bridge (`web/out/rust-core.js`) is the same 52-function core loaded by the desktop executable.

See `MANIFEST.sha256` for file hashes.
