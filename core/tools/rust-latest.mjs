#!/usr/bin/env node
// La VEILLE de la chaîne Rust : la version fixée dans `rust-toolchain.toml`
// est-elle encore la dernière stable ? Une chaîne en retard, c'est des
// correctifs de sécurité qu'on n'a pas.
//
//   node core/tools/rust-latest.mjs
//
// Sort en erreur (code 1) si une stable plus récente existe, en disant
// laquelle ; code 2 si la dernière stable n'a pas pu être lue. Monter la
// chaîne : `core/README.md`, « Monter la chaîne Rust ».
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const pinned = /^channel = "(\d+\.\d+\.\d+)"$/m.exec(readFileSync(resolve(root, "rust-toolchain.toml"), "utf8"))?.[1];
if (!pinned) {
  console.error("rust-toolchain.toml : pas de version fixée (channel = \"X.Y.Z\").");
  process.exit(2);
}

/** « 1.99.1 » → [1, 99, 1]. */
const parts = (version) => version.split(".").map((part) => Number.parseInt(part, 10) || 0);
/** Vrai si `a` est plus récente que `b`. */
const newer = (a, b) => {
  const [left, right] = [parts(a), parts(b)];
  for (let index = 0; index < 3; index++) {
    if (left[index] !== right[index]) return left[index] > right[index];
  }
  return false;
};

let latest;
try {
  const response = await fetch("https://static.rust-lang.org/dist/channel-rust-stable.toml", { headers: { "User-Agent": "rust-toolchain-watch/1.0" } });
  if (!response.ok) throw new Error(`HTTP ${response.status}`);
  // « [pkg.rust] » puis « version = "1.99.1 (58cf8f9c3 2026-10-13)" ».
  const manifest = await response.text();
  latest = /\[pkg\.rust\]\s*\nversion = "(\d+\.\d+\.\d+)/.exec(manifest)?.[1];
  if (!latest) throw new Error("version illisible dans le manifeste");
} catch (error) {
  console.error(`Dernière stable non lue : ${error.message}`);
  process.exit(2);
}

if (newer(latest, pinned)) {
  console.error(`Rust ${latest} est sortie ; le cœur est fixé en ${pinned}. Monter la chaîne : core/README.md.`);
  process.exit(1);
}
console.log(`Rust ${pinned} : c'est la dernière stable.`);
