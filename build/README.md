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

## Web build patches

`web/` mirrors the files that were patched into the running `@vscode/test-web` editor on 2026-12-16. Copy them over the matching paths in a VS Code 1.150 source tree:

- `web/test-web/...` → `node_modules/.pnpm/@vscode+test-web@0.0.81.../node_modules/@vscode/test-web/...`
- `web/out/...` → `<vscode-source>/out/...`
- `web/resources/...` → `<vscode-source>/resources/...`

These patches keep the web edition visually aligned with the desktop edition: Dark Modern theme, classic menu bar, command center disabled, Microsoft-blue ribbon icons, and the desktop-style Getting Started titles.

The Rust/WASM bridge (`web/out/rust-core.js`) is the same 52-function core loaded by the desktop executable.

See `MANIFEST.sha256` for file hashes.
