/*
 * Wire the translated Rust core into a compiled VS Code 1.150 web workbench.
 *
 * Prerequisites (in C:\vscode-1.150.0), done once:
 *   corepack pnpm install --ignore-scripts          # Node 24 required
 *   pnpm run transpile-client                        # produces out/
 *   pnpm run compile-web                            # bundles web extensions
 *
 * Then run:  node bridge/wire.mjs [VSCODE_DIR]
 * It copies:
 *   - rust-core.js          -> <VSCODE_DIR>/out/rust-core.js
 *   - <name>.rs-backed.js   -> <VSCODE_DIR>/out/vs/base/common/<name>.js
 * keeping a .orig backup of each replaced module on first run.
 *
 * Start the editor afterwards:
 *   cd C:\vscode-1.150.0
 *   node scripts/code-web.js --host 127.0.0.1 --port 12345 --browserType none <web-workspace>
 *   # open http://127.0.0.1:12345
 */
import fs from 'node:fs';
import path from 'node:path';
import { createHash } from 'node:crypto';
import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const VSCODE = process.argv[2] || 'C:/vscode-1.150.0';
const OUT = path.join(VSCODE, 'out');
const COMMON = path.join(OUT, 'vs/base/common');

if (!fs.existsSync(OUT)) {
  console.error('No compiled out/ found. Run `pnpm run transpile-client` in', VSCODE);
  process.exit(1);
}

const copy = (src, dest) => {
  fs.mkdirSync(path.dirname(dest), { recursive: true });
  fs.copyFileSync(path.join(HERE, src), dest);
  console.log('wired', path.relative(VSCODE, dest));
};

// @vscode/test-web serves the unbranded `Code - OSS Dev` fallback from
// out/vs/platform/product/common/product.js (the BUILD->INSERT placeholder is
// empty in a transpile-client build). Patch those display names so the
// Microsoft TypeScript workbench looks like the real VS Code product.
// The source build has `extensionsGallery: null`, so the Extensions view can
// never search or install anything. Real vscode.dev injects a gallery through
// product configuration; @vscode/test-web merges `product.overrides.json` into
// the browser's productConfiguration (workbench.js render()). Enable the same
// marketplace endpoints vscode.dev uses so the Microsoft Extensions UI works.
const EXTENSIONS_GALLERY = {
  serviceUrl: 'https://marketplace.visualstudio.com/_apis/public/gallery',
  itemUrl: 'https://marketplace.visualstudio.com/items',
  publisherUrl: 'https://marketplace.visualstudio.com/publishers',
  resourceUrlTemplate: 'https://{publisher}.vscode-unpkg.net/{publisher}/{name}/{version}/{path}',
  extensionUrlTemplate: 'https://www.vscode-unpkg.net/_gallery/{publisher}/{name}/latest',
  controlUrl: 'https://main.vscode-cdn.net/extensions/marketplace.json',
  nlsBaseUrl: 'https://www.vscode-unpkg.net/_lp/'
};

const patchProductOverrides = () => {
  const dest = path.join(VSCODE, 'product.overrides.json');
  let overrides = {};
  if (fs.existsSync(dest)) {
    try { overrides = JSON.parse(fs.readFileSync(dest, 'utf8')); } catch { /* start fresh */ }
  }
  if (JSON.stringify(overrides.extensionsGallery) !== JSON.stringify(EXTENSIONS_GALLERY)) {
    overrides.extensionsGallery = EXTENSIONS_GALLERY;
    fs.writeFileSync(dest, JSON.stringify(overrides, null, 2) + '\n');
    console.log('patched', path.relative(VSCODE, dest), '(enable Extensions marketplace)');
  }
};

const patchProduct = () => {
  const dest = path.join(OUT, 'vs/platform/product/common/product.js');
  if (!fs.existsSync(dest)) return;
  const before = fs.readFileSync(dest, 'utf8');
  const after = before
    .replaceAll('nameShort: "Code - OSS Dev"', 'nameShort: "Code"')
    .replaceAll('nameLong: "Code - OSS Dev"', 'nameLong: "Visual Studio Code"')
    .replace('nameShort: `${product.nameShort} Dev`', 'nameShort: product.nameShort')
    .replace('nameLong: `${product.nameLong} Dev`', 'nameLong: product.nameLong')
    .replace('version: "1.104.0-dev"', 'version: "1.150.0"');
  if (after !== before) {
    fs.writeFileSync(dest, after);
    console.log('patched', path.relative(VSCODE, dest));
  }
};

// @vscode/test-web 0.0.81's fs-provider applies a strict Minimatch of the
// Quick Open filePattern to the *full URI* (e.g. `vscode-test-web://mount/README.md`),
// so filename queries like `README.md` never match: Quick Open shows
// "No matching results" and the user cannot open files. Quick Open already
// fuzzy-scores returned URIs, so disable that provider-side filter.
// VS Code Web deliberately disables "Open Folder..." in a plain (non-remote)
// web build: OpenFolderWorkspaceSupportContext is `isNative || remoteAuthority`
// which is false here, and the web FileDialogService.pickFolderAndOpen() throws
// "Can't open folders, try adding a folder to the workspace instead."
//
// Chromium's File System Access API (showDirectoryPicker) is available and
// web.main.js already registers an HTMLFileSystemProvider for the `file:`
// scheme, so a picked directory handle can be persisted to IndexedDB and
// reopened after the `?folder=file:///...` reload. Enable that real path so
// File > Open Folder... works exactly like vscode.dev. `?folder=` in the URL
// takes precedence over the server-side mount (WorkspaceProvider.create).
const patchOpenFolder = () => {
  const patchOnce = (rel, replacements) => {
    const dest = path.join(OUT, rel);
    if (!fs.existsSync(dest)) return;
    const backup = path.join(OUT, '.orig-' + path.basename(dest));
    if (!fs.existsSync(backup)) fs.copyFileSync(dest, backup);
    const before = fs.readFileSync(backup, 'utf8');
    let after = before;
    for (const [from, to] of replacements) {
      if (!after.includes(from)) {
        console.warn('  skip (pattern not found)', rel, '::', from.slice(0, 60));
        continue;
      }
      after = after.replace(from, to);
    }
    if (after !== before) {
      fs.writeFileSync(dest, after);
      console.log('patched', rel, '(enables File System Access folder picking)');
    }
  };

  patchOnce('vs/workbench/browser/contextkeys.js', [
    [
      'this.openFolderWorkspaceSupportContext.set(isNative || typeof this.environmentService.remoteAuthority === "string");',
      'this.openFolderWorkspaceSupportContext.set(isNative || typeof this.environmentService.remoteAuthority === "string" || typeof mainWindow.showDirectoryPicker === "function");'
    ],
    [
      'this.enterMultiRootWorkspaceSupportContext.set(isNative || typeof this.environmentService.remoteAuthority === "string");',
      'this.enterMultiRootWorkspaceSupportContext.set(isNative || typeof this.environmentService.remoteAuthority === "string" || typeof mainWindow.showDirectoryPicker === "function");'
    ]
  ]);

  patchOnce('vs/workbench/services/dialogs/browser/fileDialogService.js', [
    [
      `  async pickFolderAndOpen(options) {
    const schema = this.getFileSystemSchema(options);
    if (!options.defaultUri) {
      options.defaultUri = await this.defaultFolderPath(schema);
    }
    if (this.shouldUseSimplified(schema)) {
      return super.pickFolderAndOpenSimplified(schema, options);
    }
    throw new Error(localize("pickFolderAndOpen", "Can't open folders, try adding a folder to the workspace instead."));
  }`,
      `  async pickFolderAndOpen(options) {
    const activeWindow = getActiveWindow();
    if (WebFileSystemAccess.supported(activeWindow)) {
      let handle;
      try {
        handle = await activeWindow.showDirectoryPicker();
      } catch (error) {
        return;
      }
      if (!WebFileSystemAccess.isFileSystemDirectoryHandle(handle)) {
        return;
      }
      const uri = await this.fileSystemProvider.registerDirectoryHandle(handle);
      return this.hostService.openWindow([{ folderUri: uri }], { forceNewWindow: options.forceNewWindow, remoteAuthority: options.remoteAuthority });
    }
    const schema = this.getFileSystemSchema(options);
    if (!options.defaultUri) {
      options.defaultUri = await this.defaultFolderPath(schema);
    }
    if (this.shouldUseSimplified(schema)) {
      return super.pickFolderAndOpenSimplified(schema, options);
    }
    throw new Error(localize("pickFolderAndOpen", "Can't open folders, try adding a folder to the workspace instead."));
  }`
    ]
  ]);
};

// Webview content (extension READMEs, Markdown previews, notebooks, etc.) is
// rendered in an iframe whose origin comes from `webEndpointUrlTemplate`.
// @vscode/test-web injects `{{uuid}}.<host>`, relying on wildcard DNS like
// `*.vscode.dev`. On localhost there is no wildcard DNS, so
// `<uuid>.127.0.0.1` cannot resolve and the README iframe loads `about:blank`
// -> extension detail pages look empty. Drop the `{{uuid}}.` subdomain so the
// webview iframe is same-origin and renders.
const patchWebviewOrigin = () => {
  const pnpmDir = path.join(VSCODE, 'node_modules/.pnpm');
  if (!fs.existsSync(pnpmDir)) return;
  const entry = fs.readdirSync(pnpmDir).find((e) => e.startsWith('@vscode+test-web@'));
  if (!entry) return;
  const file = path.join(pnpmDir, entry, 'node_modules/@vscode/test-web/out/server/workbench.js');
  if (fs.existsSync(file)) {
    const before = fs.readFileSync(file, 'utf8');
    const after = before.replaceAll('{{uuid}}.', '');
    if (after !== before) {
      fs.writeFileSync(file, after);
      console.log('patched', path.relative(VSCODE, file), '(same-origin webview for extension READMEs)');
    }
  }

  // The webview bootstrap also checks that its own hostname equals the hash
  // it was launched with. With same-origin hosting that check fails, so allow
  // the case where the iframe is served from the parent's own hostname.
  const pre = path.join(OUT, 'vs/workbench/contrib/webview/browser/pre/index.html');
  if (fs.existsSync(pre)) {
    // Restore from the pristine backup first so this patch is idempotent and
    // CSP hashes stay in sync on every run.
    const backup = path.join(OUT, '.orig-webview-pre-index.html');
    if (!fs.existsSync(backup)) fs.copyFileSync(pre, backup);
    let html = fs.readFileSync(backup, 'utf8');
    const from = "if (hostname === parentOriginHash || hostname.startsWith(parentOriginHash + '.')) {";
    const to = "if (hostname === parentOriginHash || hostname.startsWith(parentOriginHash + '.') || hostname === new URL(parentOrigin).hostname) {";
    if (html.includes(from)) {
      html = html.replace(from, to);
      // The bootstrap is a single inline <script> locked by a sha256 hash in
      // its CSP. After editing it, recompute and replace that hash or the
      // whole script is blocked.
      const m = html.match(/<script[^>]*>([\s\S]*?)<\/script>/);
      if (m) {
        // The static server normalizes CRLF -> LF before the browser hashes
        // the inline script, so hash the LF form to match what CSP checks.
        const normalized = m[1].replace(/\r\n/g, '\n');
        const hash = createHash('sha256').update(normalized, 'utf8').digest('base64');
        html = html.replace(/sha256-[A-Za-z0-9+/=]+/, 'sha256-' + hash);
      }
      fs.writeFileSync(pre, html);
      console.log('patched', path.relative(VSCODE, pre), '(allow same-origin webview, CSP hash updated)');
    }
  }
};

const patchFsProvider = () => {
  const pnpmDir = path.join(VSCODE, 'node_modules/.pnpm');
  if (!fs.existsSync(pnpmDir)) return;
  const entry = fs.readdirSync(pnpmDir).find((e) => e.startsWith('@vscode+test-web@'));
  if (!entry) return;
  const root = path.join(pnpmDir, entry, 'node_modules/@vscode/test-web');
  const dist = path.join(root, 'fs-provider/dist/fsExtensionMain.js');
  const pkg = path.join(root, 'fs-provider/package.json');
  if (fs.existsSync(dist)) {
    const before = fs.readFileSync(dist, 'utf8');
    const after = before.replace(
      'const glob = pattern ? new minimatch_1.Minimatch(pattern) : undefined;',
      'const glob = undefined; // patched: Quick Open fuzzy-scores URIs itself'
    );
    if (after !== before) {
      fs.writeFileSync(dist, after);
      console.log('patched', path.relative(VSCODE, dist));
    }
  }
  if (fs.existsSync(pkg)) {
    const before = fs.readFileSync(pkg, 'utf8');
    const after = before.replace('"workspaceSuffix": "Test Files"', '"workspaceSuffix": "vscode-rust"');
    if (after !== before) {
      fs.writeFileSync(pkg, after);
      console.log('patched', path.relative(VSCODE, pkg));
    }
  }
};

copy('rust-core.js', path.join(OUT, 'rust-core.js'));
patchProductOverrides();
patchProduct();
patchOpenFolder();
patchWebviewOrigin();
patchFsProvider();

// Every Rust-backed module imports a `*-ms.js` fallback (the untouched MS
// original) for values that cannot cross a JSON/WASM boundary (undefined,
// functions, symbols, non-integer numbers). Generate those from the current
// originals on first run, then install the Rust-backed drop-in.
for (const name of ['uuid', 'numbers', 'uint', 'objects', 'types', 'range']) {
  const dest = path.join(COMMON, name + '.js');
  const fallback = path.join(COMMON, name + '-ms.js');
  const backup = path.join(COMMON, '.orig-' + name + '.js');
  if (fs.existsSync(dest) && !fs.existsSync(backup)) {
    fs.copyFileSync(dest, backup); // keep Microsoft's original once
  }
  // The fallback is always the pristine MS implementation from the backup.
  if (fs.existsSync(backup) && !fs.existsSync(fallback)) {
    fs.copyFileSync(backup, fallback);
  }
  copy(name + '.rs-backed.js', dest);
}

console.log('\nDone. Start with:');
console.log(`  cd ${VSCODE}`);
console.log('  node scripts/code-web.js --host 127.0.0.1 --port 12345 --browserType none <web-workspace>');
