// Mechanical translation of VS Code src/vs/base/common/charCode.ts
// into Rust constants. Run: node tools/port_charcode.mjs
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { dirname } from "node:path";

const source = "C:/vscode-1.150.0/src/vs/base/common/charCode.ts";
const target = "src/vs/base/common/char_code.rs";

const lines = readFileSync(source, "utf8").split(/\r?\n/);
const start = lines.findIndex((line) => line.includes("export const enum CharCode"));
let end = start + 1;
while (end < lines.length && !/^\}/.test(lines[end])) end++;

const upperSnake = (name) => {
  // TS has both `A = 65` and `a = 97`; keep them distinguishable.
  if (/^[a-z]$/.test(name)) return `${name.toUpperCase()}_LOWER`;
  return name.replace(/([a-z0-9])([A-Z])/g, "$1_$2").toUpperCase();
};
const usedNames = new Set();
const uniqueName = (name) => {
  let candidate = name;
  let suffix = 2;
  while (usedNames.has(candidate)) candidate = `${name}_${suffix++}`;
  usedNames.add(candidate);
  return candidate;
};

const out = [];
out.push("// Copyright (c) Microsoft Corporation. All rights reserved.");
out.push("// Licensed under the MIT License. See License.txt in the project root for license information.");
out.push("//");
out.push("// Ported from src/vs/base/common/charCode.ts (VS Code 1.150).");
out.push("// An inlined enum containing useful character codes.");
out.push("");

let comments = [];
for (let i = start + 1; i < end; i++) {
  const raw = lines[i];
  const line = raw.trim();
  if (line.startsWith("/**") || line.startsWith("*") || line.startsWith("*/")) {
    comments.push(line);
    continue;
  }
  if (line.startsWith("//")) {
    comments.push(line);
    continue;
  }
  const withoutTrailingComment = line.replace(/\/\/.*$/, "").trim();
  const match = withoutTrailingComment.match(/^([A-Za-z][A-Za-z0-9_]*)\s*=\s*([^,]+),?$/);
  if (!match) {
    if (withoutTrailingComment) console.warn("skipped:", withoutTrailingComment);
    continue;
  }
  for (const comment of comments) out.push(`//${comment.slice(1)}`);
  comments = [];
  out.push(`pub const ${uniqueName(upperSnake(match[1]))}: u16 = ${match[2].trim()};`);
}

mkdirSync(dirname(target), { recursive: true });
writeFileSync(target, out.join("\n") + "\n", "utf8");
console.log(`wrote ${target} (${out.length} lines)`);
