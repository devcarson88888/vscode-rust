// Rust-core-backed drop-in for VS Code 1.150 base/common/uuid.js
// Exports keep Microsoft's exact signatures; the implementation calls the
// translated Rust core compiled to WASM (see repo: vscode-rust).
import * as core from '../../../rust-core.js';
import * as ms from './uuid-ms.js';
const _hexSeed = new Uint8Array(16);
function _seed() { crypto.getRandomValues(_hexSeed); return _hexSeed; }
export const isUUID = (value) => typeof value === 'string' ? core.isUUID(value) : ms.isUUID(value);
export const generateUuid = () => core.generateUuid(_seed());
export const prefixedUuid = (namespace) => typeof namespace === 'string' ? core.prefixedUuid(namespace, _seed()) : ms.prefixedUuid(namespace);
