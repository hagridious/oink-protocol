#!/usr/bin/env node
// Boundary gate: protocol stays pure (no I/O / HTTP / DB / UI).
import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative } from "node:path";

const root = process.cwd();
const forbiddenDeps = new Set(["tokio", "axum", "reqwest", "rusqlite", "leptos", "tauri", "hyper", "tower"]);
const meta = JSON.parse(execFileSync("cargo", ["metadata", "--format-version", "1", "--no-deps"], { encoding: "utf8" }));
const deps = new Set(meta.packages.flatMap((p) => p.dependencies.map((d) => d.name)));
const badDeps = [...deps].filter((d) => forbiddenDeps.has(d));
if (badDeps.length) {
  console.error(`FAIL protocol depends on: ${badDeps.join(", ")}`);
  process.exit(1);
}

const badSource = [];
const walk = (dir) => {
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) walk(path);
    else if (name.endsWith(".rs")) {
      const text = readFileSync(path, "utf8");
      for (const needle of ["std::fs", "std::net", "std::process", "std::io", "reqwest::", "axum::", "rusqlite::"]) {
        if (text.includes(needle)) badSource.push(`${relative(root, path)}: ${needle}`);
      }
      if (relative(root, path) !== "src/state.rs" && text.includes("std::env")) {
        badSource.push(`${relative(root, path)}: std::env is only allowed in src/state.rs`);
      }
    }
  }
};
walk(join(root, "src"));
if (badSource.length) {
  console.error("FAIL protocol source contains I/O/HTTP/DB:");
  for (const line of badSource) console.error(`  ${line}`);
  process.exit(1);
}
console.log("PASS oink-protocol is pure: no forbidden deps, no I/O/HTTP/DB source");
