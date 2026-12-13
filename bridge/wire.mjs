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
 *   node scripts/code-web.js --host 127.0.0.1 --port 8080 --browserType none <folder-to-open>
 *   # open http://127.0.0.1:8080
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

copy('rust-core.js', path.join(OUT, 'rust-core.js'));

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
console.log('  node scripts/code-web.js --host 127.0.0.1 --port 8080 --browserType none <folder>');
