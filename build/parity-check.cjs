const fs = require('fs');
const acorn = require('C:/Users/Administrator/Documents/vscode-main/node_modules/.pnpm/acorn@8.16.0/node_modules/acorn/dist/acorn.js');
const OUT = 'C:/Users/Administrator/Documents/VSCode-win32-x64/resources/app/out';
const R = require(OUT + '/rust/vscode_core_napi.node');
const metaShim = '({dirname:"C:/Users/Administrator/Documents/VSCode-win32-x64/resources/app/out"})';

// Module-level constants referenced by the extracted functions.
Object.assign(globalThis, {
  CHAR_FORWARD_SLASH: 47,
  CHAR_BACKWARD_SLASH: 92,
  CHAR_UPPERCASE_A: 65,
  CHAR_UPPERCASE_Z: 90,
  CHAR_LOWERCASE_A: 97,
  CHAR_LOWERCASE_Z: 122,
  posix: { sep: '/' },
  isWindows: true,
  isWindows2: true,
  Ellipsis: '…',
  encodeTable: { 35: '%23', 63: '%3F' },
  _rEncodedAsHex: /(%[0-9A-Za-z][0-9A-Za-z])+/g,
  WINDOWS_INVALID_FILE_CHARS: /[\\/:*?"<>|]/g,
  UNIX_INVALID_FILE_CHARS: /[/]/g,
  WINDOWS_FORBIDDEN_NAMES: /^(con|prn|aux|clock\$|nul|lpt[0-9]|com[0-9])(\.(.*?))?$/i,
  UNUSUAL_LINE_TERMINATORS: /[\u2028\u2029]/,
});

const F = {};
for (const bundle of ['mainImpl.js', 'vs/workbench/workbench.desktop.main.js']) {
  const src = fs.readFileSync(OUT + '/' + bundle + '.prerustmig.bak', 'utf8');
  const ast = acorn.parse(src, { ecmaVersion: 'latest', sourceType: 'module', allowHashBang: true });
  const SECTION_RE = /^\/\/ (src\/vs\/[^ \n]+\.ts)$/gm;
  const secs = [];
  for (const m of src.matchAll(SECTION_RE)) secs.push({ pos: m.index, mod: m[1].slice(7, -3) });
  const at = p => {
    let l = 0, h = secs.length - 1, a = null;
    while (l <= h) {
      const m = (l + h) >> 1;
      if (secs[m].pos <= p) { a = secs[m]; l = m + 1; } else h = m - 1;
    }
    return a;
  };
  for (const n of ast.body) {
    if (n.type !== 'FunctionDeclaration' || !n.id) continue;
    const s = at(n.start);
    if (!s) continue;
    const key = s.mod + '#' + n.id.name;
    if (F[key]) continue;
    const code = src.slice(n.start, n.end).replace(/import\.meta/g, metaShim);
    try { F[key] = eval('(' + code + ')'); } catch {}
  }
}
// Make helper functions available as globals to extracted function bodies.
for (const [key, fn] of Object.entries(F)) {
  const name = key.split('#')[1];
  if (!(name in globalThis)) globalThis[name] = fn;
}

const cases = [
  ['base/common/strings#htmlAttributeEncodeValue', 'htmlAttributeEncodeValue', ['<a href="x" & \'y\'>']],
  ['base/common/strings#compareSubstring', 'compareSubstring', ['abcdef', 'abq', 0, 6, 0, 6]],
  ['base/common/strings#compareSubstringIgnoreCase', 'compareSubstringIgnoreCase', ['AbCd', 'ABCD', 0, 4, 0, 4]],
  ['base/common/strings#isLowerAsciiLetter', 'isLowerAsciiLetter', [97]],
  ['base/common/strings#isUpperAsciiLetter', 'isUpperAsciiLetter', [65]],
  ['base/common/strings#isHighSurrogate', 'isHighSurrogate', [0xD83D]],
  ['base/common/strings#isLowSurrogate', 'isLowSurrogate', [0xDE00]],
  ['base/common/strings#computeCodePoint', 'computeCodePoint', [0xD83D, 0xDE00]],
  ['base/common/strings#startsWithUTF8BOM', 'startsWithUTF8BOM', ['\uFEFFhello']],
  ['base/common/strings#stripUTF8BOM', 'stripUTF8BOM', ['\uFEFFhello']],
  ['base/common/strings#truncateMiddle', 'truncateMiddle', ['abcdefghij', 6, '…']],
  ['base/common/strings#truncateLongLines', 'truncateLongLines', ['abc\ndefghij\nkl', 5, '…']],
  ['base/common/strings#uppercaseFirstLetter', 'uppercaseFirstLetter', ['hello']],
  ['base/common/strings#fuzzyContains', 'fuzzyContains', ['Hello World', 'hwo']],
  ['base/common/strings#containsUppercaseCharacter', 'containsUppercaseCharacter', ['\\H', true]],
  ['base/common/strings#containsUnusualLineTerminators', 'containsUnusualLineTerminators', ['a\u2028b']],
  ['base/common/strings#equals2', 'strEqualsIgnoreCase', ['AbC', 'aBc', true]],
  ['base/common/path#isPathSeparator', 'pathIsPathSeparator', [92]],
  ['base/common/path#isPosixPathSeparator', 'pathIsPosixPathSeparator', [47]],
  ['base/common/path#isWindowsDeviceRoot', 'pathIsWindowsDeviceRoot', [90]],
  ['base/common/path#formatExt', 'pathFormatExt', ['ts']],
  ['base/common/extpath#toSlashes', 'toSlashes', ['a\\b\\c']],
  ['base/common/extpath#toPosixPath', 'toPosixPath', ['C:\\Users\\me']],
  ['base/common/extpath#isWindowsDriveLetter', 'isWindowsDriveLetter', [65]],
  ['base/common/extpath#hasDriveLetter', 'hasDriveLetter', ['C:\\a', true]],
  ['base/common/extpath#isUNC', 'isUNC', ['\\\\server\\share']],
  ['base/common/extpath#isValidBasename', 'isValidBasename', ['CON', true]],
  ['base/common/extpath#isEqual', 'extpathIsEqual', ['C:\\A', 'c:\\a', true]],
  ['base/common/uri#encodeURIComponentMinimal', 'encodeURIComponentMinimal', ['a/b?c#d']],
  ['base/common/uri#decodeURIComponentGraceful', 'decodeURIComponentGraceful', ['a%20b']],
  ['base/common/uri#percentDecode', 'percentDecode', ['a%20b%E0%A4%A']],
  ['base/common/hash#numberHash', 'numberHash', [5, 0]],
  ['base/common/hash#booleanHash', 'booleanHash', [true, 0]],
  ['base/common/hash#stringHash', 'stringHash', ['abc', 0]],
  ['base/common/hash#leftRotate', 'leftRotate', [0x12345678, 4, 32]],
  ['base/common/color#roundFloat', 'roundFloat', [-1.235, 2]],
  ['base/common/platform#PlatformToString', 'platformToString', [3]],
];
let pass = 0, fail = 0;
for (const [jsName, rustName, args] of cases) {
  let a, b;
  try { a = F[jsName](...args); } catch (e) { a = 'THROW:' + e.message; }
  try { b = R[rustName](...args); } catch (e) { b = 'THROW:' + e.message; }
  if (JSON.stringify(a) === JSON.stringify(b)) pass++;
  else { fail++; console.log('MISMATCH', jsName, JSON.stringify(args), 'JS=', JSON.stringify(a), 'RS=', JSON.stringify(b)); }
}
console.log('parity:', pass, 'passed,', fail, 'failed');
