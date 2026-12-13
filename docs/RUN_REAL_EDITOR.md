# Running Microsoft's real VS Code 1.150 editor on the Rust core

This is **Microsoft's actual VS Code workbench** (`C:\vscode-1.150.0\src\vs\workbench`,
`...\editor`, `...\code\browser`), compiled from source and served by VS Code's
own `@vscode/test-web`. It is not a custom UI. The only modification: five
`src/vs/base/common/*.ts` modules — after compilation — are swapped for
drop-ins that call the translated Rust core compiled to WebAssembly.

Verified result: the workbench boots, mounted workspace file tree renders,
`README.md` opens in a real Monaco editor with syntax highlighting —
**0 console errors, 0 failed requests**. Screenshot: `demo/workbench.png`.

## Architecture of the running app

```
Browser (Microsoft VS Code workbench, compiled from C:\vscode-1.150.0\src)
   imports vs/base/common/{uuid,numbers,uint,objects,types}.js
        |
        v  (swapped at build time by bridge/wire.mjs)
   bridge/*.rs-backed.js   drop-ins, same export names/signatures
        |
        v
   out/rust-core.js        wasm-bindgen glue, WASM inlined (initSync)
        |
        v
   vscode-core (src/vs/base/common/*.rs)  <- faithful Rust translation
```

Values cross the JS/WASM boundary as JSON. Cases that cannot be represented in
JSON (`undefined`, functions, symbols) fall back to Microsoft's original body
(kept as `*.js-ms` beside each swapped module), so behaviour never regresses.

## One-time setup

1. **Node 24.22.3** (VS Code 1.150's `.nvmrc`). A local copy was downloaded to
   `C:\vscode-1.150.0\.node24\node-v24.22.3-win-x64`; put it first on PATH.
2. Enable pnpm into that Node dir so nested scripts find it:
   `corepack enable --install-directory <node24-dir>`
3. Dependencies:
   `pnpm install --ignore-scripts` in `C:\vscode-1.150.0`.
   `--ignore-scripts` skips native modules (`@vscode/native-watchdog`,
   `@vscode/deviceid`) that need Spectre-mitigated MSVC libs; the web build
   does not use them. A few `build/` deps missing from the snapshot's lockfile
   were fetched directly with `npm pack` into `build/node_modules`.
4. Compile the workbench:
   ```
   pnpm run transpile-client    # src -> out/ (12,401 files)
   pnpm run compile-web         # bundle web extensions
   ```

## Wire the Rust core and run

```bash
node bridge/wire.mjs C:/vscode-1.150.0
cd C:/vscode-1.150.0
node scripts/code-web.js --host 127.0.0.1 --port 8080 --browserType none \
  "C:/Users/Administrator/WorkBuddy/2026-12-13-21-25-01/vscode-rust"
# open http://127.0.0.1:8080
```

`wire.mjs` keeps a `.orig-<name>.js` backup of each original module, so the
swap is reversible.

## Validation

`demo/validate-workbench.mjs` drives a headless Chromium through the running
server, opens `README.md` from the explorer and reports the workbench/editor
DOM state plus console/network errors. Last run: workbench + editor present,
0 errors. It also saves `demo/workbench.png`.

Note: the web-server process stays running in the background on port 8080;
stop it with `kill <pid>` when done.

## Scope and honesty

- This runs the **real** workbench/editor TypeScript — no reimplementation.
- Only five `base/common` modules are Rust-backed so far (the ones translated
  with matching behaviour). The other ~152 files in `base/common` are still
  their Microsoft implementation until translated and wired.
- `bridge/rust-core.js` is generated from `crates/core-wasm` + the wasm-bindgen
  output in `wasm/`; regenerate it if the Rust core changes (see the inline
  comment in that file and docs/WASM_INTEGRATION.md).
