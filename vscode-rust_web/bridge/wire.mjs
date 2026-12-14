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
patchProduct();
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
