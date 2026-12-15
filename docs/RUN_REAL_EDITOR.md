# Running Microsoft's real VS Code 1.150 editor on the Rust core

This is **Microsoft's actual VS Code workbench** (`C:\vscode-1.150.0\src\vs\workbench`,
`...\editor`, `...\code\browser`), compiled from source and served by VS Code's
own `@vscode/test-web`. It is not a custom UI. The only modification: six
`src/vs/base/common/*.ts` modules — after compilation — are swapped for
drop-ins that call the translated Rust core compiled to WebAssembly.

Verified result: the workbench boots, mounted workspace file tree renders,
`README.md` opens in a real Monaco editor with syntax highlighting —
**0 console errors, 0 failed requests**. Screenshot: `demo/workbench.png`.

### vscode.dev feature parity

The full Microsoft workbench is present (all 107 `contrib` modules: Extensions,
Search, Source Control, Terminal, Notebook, Testing, Timeline, Comments). What
was missing was **product configuration**: the OSS source build ships
`extensionsGallery: null`, so the Extensions view could not search or install
anything. `bridge/wire.mjs` now writes the real marketplace endpoints into
`C:/vscode-1.150.0/product.overrides.json`, which `@vscode/test-web` merges into
the browser's `productConfiguration`. Verified: `Ctrl+Shift+X` opens Extensions,
searching `python` returns 11 real results (Python, Python Debugger, …) with
`extensionquery` HTTP 200. Search (`Ctrl+Shift+F`), Source Control
(`Ctrl+Shift+G`), Extensions (`Ctrl+Shift+X`) and Settings (`Ctrl+,`) all open;
0 console errors. `File > Open Folder...` uses the browser File System Access
API exactly like vscode.dev (see below).

**Extension detail READMEs** were blank until `patchWebviewOrigin()` ran.
Webview content lives in an iframe whose origin is a hash subdomain
(`{{uuid}}.<host>`), which relies on wildcard DNS (`*.vscode.dev`). On localhost
there is no wildcard DNS, so the iframe never loaded. The patch makes the
webview same-origin (drops `{{uuid}}.`), relaxes the iframe's hostname check to
allow the parent hostname, and recomputes the inline script's sha256 so its CSP
still passes. Verified: clicking Python shows the full README (title, links,
sections). `demo/ext-detail-fixed.png`. Note: extension *installation* is still
a web-platform limitation of `@vscode/test-web` (the install button can hang in
`Installing`); browsing and reading details work fully.

## Architecture of the running app

```
Browser (Microsoft VS Code workbench, compiled from C:\vscode-1.150.0\src)
   imports vs/base/common/{uuid,numbers,uint,objects,types,range}.js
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
# Clean web workspace: tracked source only, no target/ build artifacts
mkdir -p C:/Users/Administrator/WorkBuddy/2026-12-13-21-25-01/vscode-rust-web-workspace
git archive HEAD | tar -x -C C:/Users/Administrator/WorkBuddy/2026-12-13-21-25-01/vscode-rust-web-workspace
cd C:/vscode-1.150.0
node scripts/code-web.js --host 127.0.0.1 --port 12345 --browserType none \
  "C:/Users/Administrator/WorkBuddy/2026-12-13-21-25-01/vscode-rust-web-workspace"
# open http://127.0.0.1:12345
```

`wire.mjs` keeps a `.orig-<name>.js` backup of each original module, so the
swap is reversible. It also patches the compiled `product.js` fallback from
`Code - OSS Dev` to `Visual Studio Code` / `Code`, because a
`transpile-client` build has an empty `BUILD->INSERT_PRODUCT_CONFIGURATION`.
Finally it patches `@vscode/test-web`'s bundled fs-provider (see below).

### Why Quick Open showed "No matching results" (fixed)

`@vscode/test-web` 0.0.81's `fs-provider/dist/fsExtensionMain.js` applies
`new Minimatch(query.pattern)` to the **full URI** in
`provideFileSearchResults`, e.g. `vscode-test-web://mount/README.md`. Quick Open
passes the typed text as `filePattern` (`README.md` / `wire.mjs`), so the strict
glob never matches and Ctrl+P says `No matching results`. Only path-like input
such as `src/lib.rs` worked, via VS Code's separate relative-path lookup.

`wire.mjs` disables that provider-side glob (`const glob = undefined`); Quick
Open already fuzzy-scores the returned URIs itself. Verified: `README.md`,
`Cargo.toml`, `src/lib.rs`, `wire.mjs` all return results.

A second issue: the provider stops at Quick Open's **512 result** cap. Mounting
the raw repo includes `target/` (thousands of Rust build artifacts), so results
can be truncated. Mounting a `git archive` of tracked files keeps 117 files,
below the cap. Explorer double-click always worked regardless.

### Why "Open Folder..." was missing / couldn't open a local folder (fixed)

This is **VS Code Web** running in a browser, not the Electron desktop app. A
browser cannot hand arbitrary local disk paths to the workbench — a folder can
only come from (a) a **server-side mount** (`@vscode/test-web`'s `folderMountPath`)
or (b) the browser's **File System Access API** (`showDirectoryPicker`).

This build had both paths disabled:

- `OpenFolderWorkspaceSupportContext` / `EnterMultiRootWorkspaceSupportContext`
  were `isNative || remoteAuthority` — both false in a plain web build — so
  `File > Open Folder...` and `Add Folder to Workspace...` were hidden.
- The web `FileDialogService.pickFolderAndOpen()` unconditionally threw
  `"Can't open folders, try adding a folder to the workspace instead."`.

`bridge/wire.mjs` now patches the compiled workbench (keeping `.orig-*.js`
backups in `out/`) so that when `showDirectoryPicker` is available the real
folder picker runs, registers a `file:` directory handle, and reopens the
workbench with `?folder=file:///...`. Verified: both menu items are present and
choosing a folder navigates to `?folder=file:///...`. `WorkspaceProvider.create`
reads that query parameter before the server-side mount, so the picked folder
wins. The picker uses the **real browser dialog** — it cannot be automated
headlessly, and a stub handle is not structured-cloneable into IndexedDB.

If the browser blocks the native picker (some embedded webviews do), use the
mount launcher instead — it always works because the folder is served by the
server, not read from disk by the browser:

```bash
node bridge/open-folder.mjs "C:/your/local/folder"       # http://127.0.0.1:12345
node bridge/open-folder.mjs "C:/your/local/folder" 8080  # custom port
```

### Branding / test-harness labels

The `Code - OSS Dev` / `[Test Files]` / `Test Files` strings are not a custom UI:
they come from Microsoft's open-source build (`out/vs/platform/product/common/product.js`
fallback) and `@vscode/test-web`'s `fs-provider/package.json`
`resourceLabelFormatters.workspaceSuffix`. Local overrides:
`C:/vscode-1.150.0/product.overrides.json` + the `wire.mjs` product patch, and
`workspaceSuffix: "vscode-rust"` in the fs-provider package (also applied by
`wire.mjs` when it still says `Test Files`). Now the title reads
`Visual Studio Code`, the command center `/ [vscode-rust]`, status bar
`vscode-rust`.

## Validation

`demo/validate-workbench.mjs` drives a headless Chromium through the running
server, checks Quick Open results and reports the workbench/editor DOM state
plus console/network errors. `demo/diagnose-open.mjs` independently opens 8
files (text, 271 KB JS, binary `.wasm`, PNG) by Explorer double-click.
Last run: workbench + editor present, 0 console errors, 0 failed requests.
`demo/workbench.png` is the captured screenshot.

Note: the web-server process stays running in the background on port 12345;
stop it with `kill <pid>` when done.

## Scope and honesty

- This runs the **real** workbench/editor TypeScript — no reimplementation.
- Only six `base/common` modules are Rust-backed so far (the ones translated
  with matching behaviour). The other ~151 files in `base/common` are still
  their Microsoft implementation until translated and wired.
- `bridge/rust-core.js` is generated from `crates/core-wasm` + the wasm-bindgen
  output in `wasm/`; regenerate it if the Rust core changes (see the inline
  comment in that file and docs/WASM_INTEGRATION.md).
