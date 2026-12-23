// Systematically delegate non-UI feature functions in compiled VS Code bundles
// to the Rust core (N-API in Node processes, Rust/WASM in the renderer).
// Inserts a guard at the start of each matched function body so the original TS
// implementation remains an exact fallback if Rust is unavailable.
const fs = require('fs');
const path = require('path');
const acorn = require('C:/Users/Administrator/Documents/vscode-main/node_modules/.pnpm/acorn@8.16.0/node_modules/acorn/dist/acorn.js');

const OUT = 'C:/Users/Administrator/Documents/VSCode-win32-x64/resources/app/out';
const APP = path.dirname(OUT);

const NODE_BRIDGE = `// ===== Rust core (native N-API) bridge — injected by vscode-rust =====
let __rustCore = null;
try {
  const { createRequire } = await import('node:module');
  __rustCore = createRequire(import.meta.url)('./rust/vscode_core_napi.node');
  globalThis.__rustCore = __rustCore;
  globalThis.__rust = __rustCore;
  console.log(\`[vscode-rust] Rust/N-API core initialized: \${Object.keys(__rustCore).filter(k => typeof __rustCore[k] === 'function').length} functions\`);
} catch (nativeErr) {
  console.warn('[vscode-rust] native addon unavailable:', nativeErr && nativeErr.message);
}
// ===== end Rust core bridge =====
`;

const NODE_CJS_BRIDGE = `// ===== Rust core (native N-API) bridge — injected by vscode-rust =====
let __rustCore = null;
try {
  __rustCore = require('./rust/vscode_core_napi.node');
  globalThis.__rustCore = __rustCore;
  globalThis.__rust = __rustCore;
  console.log(\`[vscode-rust] Rust/N-API core initialized: \${Object.keys(__rustCore).filter(k => typeof __rustCore[k] === 'function').length} functions\`);
} catch (nativeErr) {
  console.warn('[vscode-rust] native addon unavailable:', nativeErr && nativeErr.message);
}
// ===== end Rust core bridge =====
`;

const WASM_BRIDGE = `// ===== Rust core (WASM) bridge — injected by vscode-rust =====
let __rustWasm = null;
try {
  const __m = await import('../rust/rust-core.js');
  const __b64 = (await import('../rust/wasm-embedded.js')).default;
  const __bin = atob(__b64);
  const __bytes = new Uint8Array(__bin.length);
  for (let __i = 0; __i < __bin.length; __i++) __bytes[__i] = __bin.charCodeAt(__i);
  await __m.default(__bytes);
  __rustWasm = __m;
  globalThis.__rustWasm = __rustWasm;
  globalThis.__rust = __rustWasm;
  console.log(\`[vscode-rust] renderer Rust/WASM core initialized: \${Object.keys(__rustWasm).filter(k => typeof __rustWasm[k] === 'function').length} functions\`);
} catch (wasmErr) {
  console.warn('[vscode-rust] renderer WASM bridge unavailable:', wasmErr && wasmErr.message);
}
// ===== end Rust core bridge =====
`;

// Node N-API function mapping: module (src/vs/... .ts) -> { jsFn: rustFn or {rust, args} }
const NODE_MAP = {
  'base/common/jsonc': {
    stripComments: 'stripComments',
    parse: 'parseJsonc',
  },
  'base/common/strings': {
    isFalsyOrWhitespace: 'isFalsyOrWhitespace',
    escapeRegExpCharacters: 'escapeRegExpCharacters',
    escape: 'escapeHtml',
    count: 'strCount',
    truncate: { rust: 'truncate', args: 'value, maxLength, suffix === void 0 ? "\\u2026" : suffix' },
    trim: { rust: 'strTrim', args: 'haystack, needle === void 0 ? " " : needle' },
    ltrim: 'ltrim',
    rtrim: 'rtrim',
    convertSimple2RegExpPattern: 'convertSimple2RegExpPattern',
    splitLines: 'splitLines',
    splitLinesIncludeSeparators: 'splitLinesIncludeSeparators',
    firstNonWhitespaceIndex: 'firstNonWhitespaceIndex',
    lastNonWhitespaceIndex: { rust: 'lastNonWhitespaceIndex', args: 'str, startIndex === void 0 ? str.length - 1 : startIndex' },
    getLeadingWhitespace: { rust: 'getLeadingWhitespace', args: 'str, start === void 0 ? 0 : start, end === void 0 ? str.length : end' },
    getIndentationLength: 'getIndentationLength',
    compare: 'strCompare',
    compareIgnoreCase: 'compareIgnoreCase',
    equalsIgnoreCase: 'equalsIgnoreCase',
    startsWithIgnoreCase: 'startsWithIgnoreCase',
    endsWithIgnoreCase: 'endsWithIgnoreCase',
    commonPrefixLength: 'commonPrefixLength',
    commonSuffixLength: 'commonSuffixLength',
    isBasicASCII: 'isBasicASCII',
    containsRTL: 'containsRTL',
    joinStrings: 'joinStrings',
    format: 'formatString',
    htmlAttributeEncodeValue: 'htmlAttributeEncodeValue',
    compareSubstring: 'compareSubstring',
    compareSubstringIgnoreCase: 'compareSubstringIgnoreCase',
    isLowerAsciiLetter: 'isLowerAsciiLetter',
    isUpperAsciiLetter: 'isUpperAsciiLetter',
    isAsciiDigit: 'isAsciiDigit',
    isHighSurrogate: 'isHighSurrogate',
    isLowSurrogate: 'isLowSurrogate',
    computeCodePoint: 'computeCodePoint',
    startsWithUTF8BOM: 'startsWithUTF8BOM',
    stripUTF8BOM: 'stripUTF8BOM',
    truncateMiddle: 'truncateMiddle',
    truncateLongLines: 'truncateLongLines',
    uppercaseFirstLetter: 'uppercaseFirstLetter',
    fuzzyContains: 'fuzzyContains',
    containsUppercaseCharacter: { rust: 'containsUppercaseCharacter', args: 'target, !!ignoreEscapedChars' },
    containsUnusualLineTerminators: 'containsUnusualLineTerminators',
    equals2: { rust: 'strEqualsIgnoreCase', args: 'a, b, !!ignoreCase' },
  },
  'base/common/path': {
    isPathSeparator: 'pathIsPathSeparator',
    isPosixPathSeparator: 'pathIsPosixPathSeparator',
    isWindowsDeviceRoot: 'pathIsWindowsDeviceRoot',
    formatExt: 'pathFormatExt',
  },
  'base/common/extpath': {
    toSlashes: 'toSlashes',
    toPosixPath: 'toPosixPath',
    isWindowsDriveLetter: 'isWindowsDriveLetter',
    hasDriveLetter: 'hasDriveLetter',
    isUNC: 'isUNC',
    isValidBasename: 'isValidBasename',
    isEqual: { rust: 'extpathIsEqual', args: 'pathA, pathB, !!ignoreCase' },
  },
  'base/common/uri': {
    encodeURIComponentMinimal: 'encodeURIComponentMinimal',
    decodeURIComponentGraceful: 'decodeURIComponentGraceful',
    percentDecode: 'percentDecode',
  },
  'base/common/hash': {
    numberHash: 'numberHash',
    booleanHash: 'booleanHash',
    stringHash: 'stringHash',
    leftRotate: 'leftRotate',
  },
  'base/common/platform': {
    PlatformToString: 'platformToString',
  },
  'base/common/color': {
    roundFloat: 'roundFloat',
  },
  'base/common/objects': {
    safeStringify: 'safeStringify',
    stableStringify: 'stableStringify',
  },
  'base/common/filters': {
    matchesContiguousSubString: 'matchesContiguousSubString',
    matchesSubString: 'matchesSubString',
    matchesFuzzy: { rust: 'matchesFuzzy', args: 'word, wordToMatchAgainst, !!enableSeparateSubstringMatching' },
  },
  'base/common/jsonErrorMessages': {
    getParseErrorMessage: 'getParseErrorMessage',
  },
  'base/common/numbers': {
    clamp: 'clamp',
    formatTokenCount: 'formatTokenCount',
    rot: 'rot',
    isPointWithinTriangle: 'isPointWithinTriangle',
  },
  'base/common/uint': {
    toUint8: 'toUint8',
    toUint32: 'toUint32',
  },
  'base/common/uuid': {
    isUUID: 'isUUID',
  },
  'base/common/ports': {
    randomPort: { rust: 'randomPort', args: 'Math.random()' },
  },
};

// Renderer WASM core exports (only numeric/string primitives; guards take JSON strings)
const WASM_MAP = {
  'base/common/numbers': {
    clamp: 'clamp',
    formatTokenCount: 'formatTokenCount',
    rot: 'rot',
    isPointWithinTriangle: 'isPointWithinTriangle',
  },
  'base/common/uint': {
    toUint8: 'toUint8',
    toUint32: 'toUint32',
  },
  'base/common/uuid': {
    isUUID: 'isUUID',
  },
};

const BUNDLES = [
  { file: 'main.js', backend: 'node', link: 'globalThis.__rust = globalThis.__rustCore;' },
  { file: 'mainImpl.js', backend: 'node', prepend: NODE_BRIDGE },
  // cli.js / bootstrap-fork.js are loaded in mixed CJS/ESM contexts; leave their
  // few base/common helpers on the TS fallback to avoid loader conflicts.
  { file: 'vs/platform/terminal/node/ptyHostMain.js', backend: 'node', link: 'globalThis.__rust = globalThis.__rustNativeTerminal;' },
  { file: 'vs/workbench/api/node/extensionHostProcess.js', backend: 'node', link: 'globalThis.__rust = globalThis.__rustNativeExtHost;' },
  { file: 'vs/workbench/workbench.desktop.main.js', backend: 'wasm', prepend: WASM_BRIDGE },
];

const SECTION_RE = /^\/\/ (src\/vs\/[^ \n]+\.ts)$/gm;

function ensureBackup(file) {
  const bak = file + '.prerustmig.bak';
  if (!fs.existsSync(bak)) fs.copyFileSync(file, bak);
  return bak;
}

function patchBundle(spec) {
  const file = path.join(OUT, spec.file);
  const bak = ensureBackup(file);
  let src = fs.readFileSync(bak, 'utf8');

  const ast = acorn.parse(src, { ecmaVersion: 'latest', sourceType: 'module', allowHashBang: true });
  const map = spec.backend === 'wasm' ? WASM_MAP : NODE_MAP;

  // Collect module section markers
  const sections = [];
  for (const m of src.matchAll(SECTION_RE)) {
    sections.push({ pos: m.index, mod: m[1].slice('src/vs/'.length, -3) });
  }
  function sectionAt(pos) {
    let lo = 0, hi = sections.length - 1, ans = null;
    while (lo <= hi) {
      const mid = (lo + hi) >> 1;
      if (sections[mid].pos <= pos) { ans = sections[mid]; lo = mid + 1; }
      else hi = mid - 1;
    }
    return ans;
  }

  const insertions = [];
  const stats = {};
  for (const node of ast.body) {
    if (node.type !== 'FunctionDeclaration' || !node.id) continue;
    const sec = sectionAt(node.start);
    if (!sec) continue;
    const fnMap = map[sec.mod];
    if (!fnMap) continue;
    const entry = fnMap[node.id.name];
    if (!entry) continue;
    const rustFn = typeof entry === 'string' ? entry : entry.rust;
    const params = node.params.map(p => p.type === 'AssignmentPattern'
      ? src.slice(p.left.start, p.left.end)
      : src.slice(p.start, p.end)).join(', ');
    const args = typeof entry === 'string' ? params : entry.args;
    const guard = `const __r = globalThis.__rust; if (__r && typeof __r.${rustFn} === "function") { try { return __r.${rustFn}(${args}); } catch (__e) {} }`;
    insertions.push({ pos: node.body.start + 1, guard });
    stats[sec.mod] = (stats[sec.mod] || 0) + 1;
  }

  // Apply insertions from end to start
  insertions.sort((a, b) => b.pos - a.pos);
  for (const ins of insertions) {
    src = src.slice(0, ins.pos) + '\n' + ins.guard + src.slice(ins.pos);
  }

  if (spec.prepend) {
    src = spec.prepend + src;
  }
  if (spec.link && !src.includes('globalThis.__rust =')) {
    const marker = '// ===== end Rust core bridge =====';
    const idx = src.indexOf(marker);
    if (idx >= 0) {
      const at = idx + marker.length;
      src = src.slice(0, at) + '\n' + spec.link + src.slice(at);
    }
  }

  // Validate syntax with acorn
  acorn.parse(src, { ecmaVersion: 'latest', sourceType: 'module', allowHashBang: true });
  fs.writeFileSync(file, src, 'utf8');
  return { file: spec.file, patched: insertions.length, stats };
}

function syncProductChecksums() {
  const productPath = path.join(APP, 'product.json');
  let raw = fs.readFileSync(productPath, 'utf8');
  const product = JSON.parse(raw);
  let updated = 0;
  for (const [rel, expected] of Object.entries(product.checksums || {})) {
    const file = path.join(OUT, rel.split('/').join(path.sep));
    if (!fs.existsSync(file)) continue;
    const actual = require('crypto').createHash('sha256').update(fs.readFileSync(file)).digest('base64').replace(/=+$/, '');
    if (actual === expected) continue;
    const oldPair = `"${rel}": "${expected}"`;
    if (raw.includes(oldPair)) { raw = raw.replace(oldPair, `"${rel}": "${actual}"`); updated++; }
  }
  if (updated) fs.writeFileSync(productPath, raw, 'utf8');
  return updated;
}

let total = 0;
for (const spec of BUNDLES) {
  const r = patchBundle(spec);
  total += r.patched;
  console.log(`${r.file}: ${r.patched} Rust delegations`, JSON.stringify(r.stats));
}
console.log('total delegations:', total, 'checksums updated:', syncProductChecksums());
