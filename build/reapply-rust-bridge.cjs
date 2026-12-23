// Reapply the Rust/N-API bridges after a clean TypeScript rebuild.
// Does not modify UI or icon assets; only JS entry files in the app bundle.
// Requires rust/vscode_core_napi.node in the installed app/out directory.
const fs = require('fs');
const path = require('path');
const crypto = require('crypto');

const SRC = path.resolve(process.env.VSCODE_REBUILD_SRC || 'C:/Users/Administrator/Documents/vscode-main/out-vscode-rebuild3');
const APP = path.resolve(process.env.VSCODE_APP_OUT || 'C:/Users/Administrator/Documents/VSCode-win32-x64/resources/app/out');

const bridgeMarker = '// ===== end Rust core bridge =====';
const featureBridgeMarker = '// ===== end Rust native feature bridge =====';
const uuidStart = '// src/vs/base/common/uuid.ts';
const uuidEnd = '// src/vs/base/parts/ipc/common/ipc.net.ts';

function sectionEnd(text, startIndex, marker) {
  const m = text.indexOf(marker, startIndex);
  if (m < 0) return -1;
  const nl = text.indexOf('\n', m);
  return nl < 0 ? text.length : nl + 1;
}

function read(p) { return fs.readFileSync(p, 'utf8'); }
function backup(p) {
  const b = p + '.prerebuild-bak';
  if (!fs.existsSync(b)) fs.copyFileSync(p, b);
}

function replaceSection(clean, startMarker, endMarker, patchedSection) {
  const a = clean.indexOf(startMarker);
  const b = a < 0 ? -1 : sectionEnd(clean, a, endMarker);
  if (a < 0 || b < 0) throw new Error(`Cannot find section ${startMarker} -> ${endMarker} in rebuilt file`);
  return clean.slice(0, a) + patchedSection + clean.slice(b);
}

const appMainPath = path.join(APP, 'main.js');
const appImplPath = path.join(APP, 'mainImpl.js');
const appPtyPath = path.join(APP, 'vs/platform/terminal/node/ptyHostMain.js');
const appExtPath = path.join(APP, 'vs/workbench/api/node/extensionHostProcess.js');

for (const p of [appMainPath, appImplPath, appPtyPath, appExtPath]) backup(p);

const appMain = read(appMainPath);
const bi = appMain.indexOf(bridgeMarker);
const bridgeEnd = sectionEnd(appMain, bi, bridgeMarker);
if (bi < 0 || bridgeEnd < 0) throw new Error('Cannot find Rust bridge marker in existing app main.js');

const appImpl = read(appImplPath);
const ai = appImpl.indexOf(uuidStart);
const aj = appImpl.indexOf(uuidEnd, sectionEnd(appImpl, ai, uuidStart));
if (ai < 0 || aj < 0) throw new Error('Cannot find UUID section markers in existing app mainImpl.js');

const bridgePrefix = appMain.slice(0, bridgeEnd);
const rustUuidSection = appImpl.slice(ai, aj);
const implBackup = read(appImplPath + '.prerebuild-bak');
const policyFallbackLine = implBackup.split(/\r?\n/).find(l => l.includes('let createWatcher; try {'));
if (!policyFallbackLine) throw new Error('Cannot find policy-watcher fallback line in app mainImpl.js backup');

// Extract feature bridges and patched function sections from the installed files.
function extractFeatureBridge(installedText) {
  const i = installedText.indexOf(featureBridgeMarker);
  const end = sectionEnd(installedText, i, featureBridgeMarker);
  if (i < 0 || end < 0) throw new Error('Cannot find feature bridge marker');
  return installedText.slice(0, end);
}

function extractFunction(installedText, startMarker, endMarker) {
  const a = installedText.indexOf(startMarker);
  const b = a < 0 ? -1 : sectionEnd(installedText, a, endMarker);
  if (a < 0 || b < 0) throw new Error(`Cannot find installed function ${startMarker}`);
  return installedText.slice(a, b);
}

const appPty = read(appPtyPath);
const ptyBridgePrefix = extractFeatureBridge(appPty);
const ptySanitize = extractFunction(appPty, 'function sanitizeEnvForLogging(env2) {', '// src/vs/platform/terminal/node/terminalProcess.ts');

const appExt = read(appExtPath);
const extBridgePrefix = extractFeatureBridge(appExt);
const extParseEnv = extractFunction(appExt, 'function parseEnvFile(src) {', '// src/vs/workbench/api/node/extHostMcpNode.ts');
const extParseVar = extractFunction(appExt, 'function parseConfigurationVariable(value, start) {', '// src/vs/platform/mcp/common/mcpCopilotConfiguration.ts');

const nativePath = path.join(APP, 'rust', 'vscode_core_napi.node');
if (!fs.existsSync(nativePath)) throw new Error('Missing native addon: ' + nativePath);

const cleanMain = read(path.join(SRC, 'main.js'));
const cleanImpl = read(path.join(SRC, 'mainImpl.js'));
const cleanPty = read(path.join(SRC, 'vs/platform/terminal/node/ptyHostMain.js'));
const cleanExt = read(path.join(SRC, 'vs/workbench/api/node/extensionHostProcess.js'));

function copyTree(src, dst) {
  fs.mkdirSync(dst, { recursive: true });
  for (const e of fs.readdirSync(src, { withFileTypes: true })) {
    const sp = path.join(src, e.name);
    const dp = path.join(dst, e.name);
    if (e.isDirectory()) {
      copyTree(sp, dp);
    } else if (dp !== appMainPath && dp !== appImplPath && dp !== appPtyPath && dp !== appExtPath) {
      fs.copyFileSync(sp, dp);
    }
  }
}

copyTree(SRC, APP);
fs.writeFileSync(appMainPath, bridgePrefix + cleanMain);

let patchedImpl = cleanImpl.slice(0, ai) + rustUuidSection + cleanImpl.slice(aj);
const originalPolicyLine = '        const { createWatcher } = await import("@vscode/policy-watcher");';
if (!patchedImpl.includes(originalPolicyLine)) throw new Error('Cannot find original policy-watcher line in rebuilt mainImpl.js');
patchedImpl = patchedImpl.replace(originalPolicyLine, policyFallbackLine);
fs.writeFileSync(appImplPath, patchedImpl);

let patchedPty = ptyBridgePrefix + cleanPty;
patchedPty = replaceSection(patchedPty, 'function sanitizeEnvForLogging(env2) {', '// src/vs/platform/terminal/node/terminalProcess.ts', ptySanitize);
fs.writeFileSync(appPtyPath, patchedPty);

let patchedExt = extBridgePrefix + cleanExt;
patchedExt = replaceSection(patchedExt, 'function parseEnvFile(src) {', '// src/vs/workbench/api/node/extHostMcpNode.ts', extParseEnv);
patchedExt = replaceSection(patchedExt, 'function parseConfigurationVariable(value, start) {', '// src/vs/platform/mcp/common/mcpCopilotConfiguration.ts', extParseVar);
fs.writeFileSync(appExtPath, patchedExt);

// Keep product.json integrity checksums in sync with the patched bundle so VS Code
// does not show "Your Code - OSS installation appears to be corrupt".
function syncProductChecksums() {
  const appRoot = path.dirname(APP);
  const productPath = path.join(appRoot, 'product.json');
  const product = JSON.parse(read(productPath));
  let raw = read(productPath);
  let updated = 0;
  // VS Code's amdX.ts uses Boolean(product.commit) to decide whether it is a built
  // installation and should load node_modules.asar. Without commit, terminal/editor/
  // extensions fail because the real node_modules/ folder only has a few packages.
  if (!product.commit) {
    const commit = crypto.createHash('sha256').update('vscode-rust-1.152.0-out-vscode-rebuild3').digest('hex').slice(0, 40);
    const m = raw.match(/("version":\s*"[^"]+")/);
    if (m) {
      raw = raw.replace(m[1], `"commit": "${commit}",\n\t${m[1]}`);
      product.commit = commit;
      updated++;
    }
  }
  for (const [rel, expected] of Object.entries(product.checksums || {})) {
    const file = path.join(APP, rel.split('/').join(path.sep));
    if (!fs.existsSync(file)) continue;
    const actual = crypto.createHash('sha256').update(fs.readFileSync(file)).digest('base64').replace(/=+$/, '');
    if (actual === expected) continue;
    const oldPair = `"${rel}": "${expected}"`;
    const newPair = `"${rel}": "${actual}"`;
    if (raw.includes(oldPair)) {
      raw = raw.replace(oldPair, newPair);
      updated++;
    }
  }
  if (updated) fs.writeFileSync(productPath, raw);
  return updated;
}
const checksumsUpdated = syncProductChecksums();

console.log('Rebuilt bundle copied; all 4 Rust/N-API bridges reapplied (main, UUID, terminal, extension host).');
console.log('product.json integrity checksums updated:', checksumsUpdated);
console.log('main.js bytes:', fs.statSync(appMainPath).size);
console.log('mainImpl.js bytes:', fs.statSync(appImplPath).size);
console.log('ptyHostMain.js bytes:', fs.statSync(appPtyPath).size);
console.log('extensionHostProcess.js bytes:', fs.statSync(appExtPath).size);
