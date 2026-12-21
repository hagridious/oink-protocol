#!/usr/bin/env node
// Docs gate: markdown links resolve, the module table covers public modules, sibling
// path references resolve, and protocol docs do not use monorepo paths.
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { basename, dirname, join, relative, resolve, sep } from "node:path";

const root = process.cwd();
const docs = [join(root, "AGENTS.md"), join(root, "README.md")];
const walk = (dir) => {
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) walk(path);
    else if (name.endsWith(".md")) docs.push(path);
  }
};
walk(join(root, "docs"));
const failures = [];
for (const file of docs) {
  if (!relative(root, file).startsWith(`docs${sep}`)) continue;
  if (!/^[a-z0-9][a-z0-9-]*\.md$/.test(basename(file))) failures.push(`${relative(root, file)}: doc filename must be lowercase kebab-case`);
}

for (const file of docs) {
  if (!existsSync(file)) continue;
  const text = readFileSync(file, "utf8");
  if (relative(root, file).startsWith(`docs${sep}`) && text.includes("crates/oink-protocol/")) failures.push(`${relative(root, file)}: monorepo path crates/oink-protocol/`);
  for (const match of text.matchAll(/\[[^\]]*\]\(([^)\s]+)\)/g)) {
    const target = match[1];
    if (/^(https?:|mailto:|#)/.test(target)) continue;
    const clean = target.split("#")[0];
    if (clean && !existsSync(resolve(dirname(file), clean))) failures.push(`${relative(root, file)}: missing link ${target}`);
  }
}

// Source comments and docs pointing at sibling repos must keep resolving.
const sourceFiles = [];
const walkSource = (dir) => {
  for (const name of readdirSync(dir)) {
    const file = join(dir, name);
    if (statSync(file).isDirectory()) walkSource(file);
    else if (name.endsWith(".rs")) sourceFiles.push(file);
  }
};
walkSource(join(root, "src"));
const siblingRef = /(?<![\w/])(oink-(?:core|canvas|cli|extensions|share|umbrella|site|discover|unsplash)\/[A-Za-z0-9_./-]+)/g;
for (const file of [...docs, ...sourceFiles]) {
  if (!existsSync(file)) continue;
  const lines = readFileSync(file, "utf8").split("\n");
  for (let index = 0; index < lines.length; index++) {
    const line = lines[index];
    if (line.includes("https://github.com/")) continue;
    for (const match of line.matchAll(siblingRef)) {
      const target = match[1].replace(/[.,;:）)]+$/, "");
      if (!existsSync(resolve(root, "..", target))) {
        failures.push(`${relative(root, file)}:${index + 1}: missing sibling path ${target}`);
      }
    }
  }
}

// Public module declarations <-> docs/index.md 模块 table.
const pubMods = (text) => [...text.matchAll(/^\s*pub mod (\w+)\s*[;{]/gm)].map((match) => match[1]);
const libMods = new Set(pubMods(readFileSync(join(root, 'src/lib.rs'), 'utf8')));
const typesSource = readFileSync(join(root, 'src/types.rs'), 'utf8');
const expectedMods = new Set(libMods);
for (const name of pubMods(typesSource)) expectedMods.add(`types::${name}`);
const reexportedTypeMods = new Set();
for (const match of typesSource.matchAll(/^\s*pub use (\w+)::\*;/gm)) {
  const target = join(root, 'src', 'types', `${match[1]}.rs`);
  if (!existsSync(target)) continue;
  for (const name of pubMods(readFileSync(target, 'utf8'))) reexportedTypeMods.add(`types::${name}`);
}
const indexText = readFileSync(join(root, 'docs/index.md'), 'utf8');
const moduleStart = indexText.indexOf('## 模块');
const moduleEnd = indexText.indexOf('\n## ', moduleStart + 1);
const moduleSection = indexText.slice(moduleStart, moduleEnd < 0 ? undefined : moduleEnd);
const documentedMods = new Set();
for (const line of moduleSection.split('\n')) {
  if (!line.startsWith('|')) continue;
  const firstCell = line.split('|')[1] ?? '';
  for (const match of firstCell.matchAll(/`([^`]+)`/g)) {
    const token = match[1].trim();
    if (/^[a-z_][a-z0-9_]*(?:::[a-z_][a-z0-9_]*)?$/.test(token)) documentedMods.add(token);
  }
}
const missingMods = [...expectedMods].filter((name) => !documentedMods.has(name)).sort();
const staleMods = [...documentedMods]
  .filter((name) => !expectedMods.has(name) && !reexportedTypeMods.has(name))
  .sort();
if (moduleStart < 0) failures.push('docs/index.md: 模块 table not found');
if (missingMods.length) failures.push(`docs/index.md 模块 table missing: ${missingMods.join(', ')}`);
if (staleMods.length) failures.push(`docs/index.md 模块 table lists non-modules: ${staleMods.join(', ')}`);

if (failures.length) {
  console.error("FAIL protocol docs:");
  for (const line of failures) console.error(`  ${line}`);
  process.exit(1);
}
console.log(
  `PASS protocol docs: ${docs.length} files, links and sibling paths resolve, module table covers ${expectedMods.size} public modules, no monorepo paths`
);
