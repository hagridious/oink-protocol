#!/usr/bin/env node
// Docs gate: markdown links resolve and protocol docs do not use monorepo paths.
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
if (failures.length) {
  console.error("FAIL protocol docs:");
  for (const line of failures) console.error(`  ${line}`);
  process.exit(1);
}
console.log(`PASS protocol docs: ${docs.length} files, links resolve, no monorepo paths`);
