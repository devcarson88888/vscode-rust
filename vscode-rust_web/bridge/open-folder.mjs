/*
 * Open any local folder in the Rust-backed VS Code Web editor.
 *
 * This is the reliable way to "open a local folder" in a browser build when
 * the File System Access API picker is unavailable (e.g. an embedded webview).
 * @vscode/test-web mounts the given path at /static/mount and opens it as the
 * workspace, so the file tree and Monaco editor work exactly as they do for
 * the default workspace.
 *
 * Usage:
 *   node bridge/open-folder.mjs "C:/path/to/folder"        # port 12345
 *   node bridge/open-folder.mjs "C:/path/to/folder" 8080   # custom port
 *
 * Optional env:
 *   VSCODE_DIR      VS Code source tree (default C:/vscode-1.150.0)
 *   VSCODE_NODE     Node 24 executable (default auto-detect in VSCODE_DIR/.node24)
 */
import fs from 'node:fs';
import path from 'node:path';
import { spawn } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const REPO = path.resolve(HERE, '..');
const VSCODE = process.env.VSCODE_DIR || 'C:/vscode-1.150.0';
const PORT = process.argv[3] || '12345';
const TARGET = process.argv[2];

if (!TARGET) {
  console.error('Usage: node bridge/open-folder.mjs "<local folder>" [port]');
  process.exit(1);
}

const folder = path.resolve(TARGET);
if (!fs.existsSync(folder) || !fs.statSync(folder).isDirectory()) {
  console.error('Not a directory:', folder);
  process.exit(2);
}

// Node 24 is required by the VS Code 1.150 web build.
let node = process.env.VSCODE_NODE || process.execPath;
if (!process.env.VSCODE_NODE) {
  const nodeRoot = path.join(VSCODE, '.node24');
  if (fs.existsSync(nodeRoot)) {
    const versionDir = fs.readdirSync(nodeRoot).find((e) => e.startsWith('node-v'));
    if (versionDir) {
      const exe = path.join(nodeRoot, versionDir, process.platform === 'win32' ? 'node.exe' : 'bin/node');
      if (fs.existsSync(exe)) node = exe;
    }
  }
}

// Make sure the Rust core / WASM bridge and all web patches are current.
console.log('Wiring Rust core into', VSCODE);
const wire = path.join(REPO, 'bridge', 'wire.mjs');
const wireProc = spawn(node, [wire, VSCODE], { stdio: 'inherit' });
wireProc.on('exit', (code) => {
  if (code !== 0) {
    console.error('wire.mjs failed with', code);
    process.exit(code);
  }
  console.log(`\nStarting VS Code Web on http://127.0.0.1:${PORT}`);
  console.log('Mounted local folder:', folder);
  const codeWeb = path.join(VSCODE, 'scripts', 'code-web.js');
  const proc = spawn(node, [codeWeb, '--host', '127.0.0.1', '--port', PORT, '--browserType', 'none', folder], {
    cwd: VSCODE,
    stdio: 'inherit',
    env: { ...process.env, PATH: path.dirname(node) + path.delimiter + (process.env.PATH || '') }
  });
  proc.on('exit', (c) => process.exit(c ?? 0));
});
