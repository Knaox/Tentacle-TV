#!/usr/bin/env node
// CE QUI PÈSE dans le module web du cœur — par crate, et par domaine du cœur.
//
// Le module se télécharge avec la page : chaque domaine porté l'alourdit. Cet
// outil lit le wasm sorti de cargo (AVANT wasm-bindgen, qui retire les noms),
// additionne la taille du code de chaque fonction et la range sous son crate
// — ou, pour le cœur, sous son domaine (`tentacle_core::playback`). Un code
// générique (serde, par exemple) instancié pour un type du cœur est compté au
// domaine de ce type.
//
//   core/tools/build-wasm.sh && node core/tools/wasm-size.mjs
//   node core/tools/wasm-size.mjs --depth 3 --top 40 [chemin.wasm]
//
// Aucune dépendance : le format wasm se lit en cent lignes.
import { readFileSync } from "node:fs";
import { homedir } from "node:os";
import { basename, resolve } from "node:path";
import { execFileSync } from "node:child_process";

const args = process.argv.slice(2);
const option = (name, fallback) => {
  const at = args.indexOf(name);
  return at >= 0 ? Number(args.splice(at, 2)[1]) : fallback;
};
const depth = option("--depth", 2);
const top = option("--top", 30);

function defaultWasm() {
  const root = execFileSync("git", ["rev-parse", "--show-toplevel"], { encoding: "utf8" }).trim();
  const target = process.env.CARGO_TARGET_DIR ?? resolve(homedir(), ".cache/tentacle-coeur/target", basename(root));
  return resolve(target, "wasm32-unknown-unknown/release/tentacle_core_wasm.wasm");
}

const bytes = readFileSync(args[0] ?? defaultWasm());
let at = 8; // l'en-tête : « \0asm » et la version

function leb() {
  let result = 0;
  let shift = 0;
  for (;;) {
    const byte = bytes[at++];
    result += (byte & 0x7f) * 2 ** shift;
    if ((byte & 0x80) === 0) return result;
    shift += 7;
  }
}
const text = (length) => new TextDecoder().decode(bytes.subarray(at, (at += length)));
const limits = () => {
  const flags = leb();
  leb();
  if (flags & 1) leb();
};

let importedFunctions = 0;
const bodies = []; // la taille du corps de chaque fonction définie, dans l'ordre
const names = new Map(); // indice de fonction → nom
const sections = new Map(); // nom de section → octets

while (at < bytes.length) {
  const id = bytes[at++];
  const size = leb();
  const end = at + size;
  let label = ["custom", "type", "import", "function", "table", "memory", "global", "export", "start", "element", "code", "data", "dataCount"][id] ?? `section ${id}`;
  if (id === 2) {
    for (let count = leb(); count > 0; count -= 1) {
      text(leb());
      text(leb());
      const kind = bytes[at++];
      if (kind === 0) {
        leb();
        importedFunctions += 1;
      } else if (kind === 1) {
        at += 1;
        limits();
      } else if (kind === 2) limits();
      else if (kind === 3) at += 2;
      else leb();
    }
  } else if (id === 10) {
    for (let count = leb(); count > 0; count -= 1) {
      const start = at;
      const length = leb();
      at += length;
      bodies.push(at - start);
    }
  } else if (id === 0) {
    const name = text(leb());
    label = `custom:${name}`;
    if (name === "name") {
      while (at < end) {
        const kind = bytes[at++];
        const subEnd = leb() + at;
        if (kind === 1) for (let count = leb(); count > 0; count -= 1) names.set(leb(), text(leb()));
        at = subEnd;
      }
    }
  }
  sections.set(label, (sections.get(label) ?? 0) + size);
  at = end;
}

/** `_ZN4core3fmt…17h0123456789abcdefE` → `core::fmt::…` (le nommage d'origine de rustc). */
function demangle(symbol) {
  if (!symbol.startsWith("_ZN")) return symbol;
  const parts = [];
  let index = 3;
  while (index < symbol.length && symbol[index] !== "E") {
    const digits = /^\d+/.exec(symbol.slice(index));
    if (!digits) return symbol;
    index += digits[0].length;
    parts.push(symbol.slice(index, (index += Number(digits[0]))));
  }
  if (/^h[0-9a-f]{16}$/.test(parts.at(-1) ?? "")) parts.pop();
  const escapes = { LT: "<", GT: ">", LP: "(", RP: ")", C: ",", RF: "&", BP: "*", u20: " ", u7b: "{", u7d: "}", u5b: "[", u5d: "]", u3b: ";", u2b: "+", u27: "'" };
  return parts
    .join("::")
    .replace(/\$([A-Za-z0-9]+)\$/g, (whole, code) => escapes[code] ?? whole)
    .replace(/\.\./g, "::")
    .replace(/(^|::|[<( &])_(?=<)/g, "$1");
}

/**
 * `_RNvNtNtCs1a2b_13tentacle_core7library5cards…` → `tentacle_core::library::cards::…` : le chemin
 * PREMIER d'un nom au format v0 (le défaut de rustc depuis la 1.9x), lu identifiant par identifiant
 * depuis la racine de son crate. Approché à dessein : génériques et implémentations ne sont pas
 * déroulés — une fonction est rangée sous le module qui la définit (l'implémentation d'un trait
 * étranger pour un type du cœur est rangée sous le module du cœur où elle s'écrit).
 */
function v0Path(symbol) {
  const root = /C(?:s[0-9A-Za-z]*_)?(\d+)/.exec(symbol);
  if (!root) return symbol;
  const parts = [];
  let index = root.index + root[0].length - root[1].length;
  while (index < symbol.length && parts.length < 6) {
    const digits = /^(?:s[0-9A-Za-z]*_)?(\d+)/.exec(symbol.slice(index));
    if (!digits) break;
    const start = index + digits[0].length;
    const identifier = symbol.slice(start, start + Number(digits[1]));
    if (!/^_?[A-Za-z][A-Za-z0-9_]*$/.test(identifier)) break;
    parts.push(identifier);
    index = start + identifier.length;
  }
  return parts.join("::");
}

/** Sous quoi ranger une fonction : un domaine du cœur d'abord, sinon son crate. */
function ownerOf(name) {
  const core = new RegExp(`tentacle_core(?:::[a-z_][a-z0-9_]*){1,${depth - 1}}`).exec(name);
  if (core) return core[0];
  if (name.includes("tentacle_core_wasm")) return "tentacle_core_wasm";
  if (!name.includes("::")) return /^sqlite3|^sqlite|Vdbe|Btree|Pager|^pcache|^pager|^btree|^wal|^vdbe/.test(name) ? "C : sqlite" : "C et divers (sans crate)";
  const crate = /(?:^|[<( &*])([a-z_][a-z0-9_]*)::/.exec(name);
  return crate ? crate[1] : "divers";
}

const owners = new Map();
let named = 0;
bodies.forEach((size, index) => {
  const symbol = names.get(importedFunctions + index);
  if (symbol) named += 1;
  const owner = symbol ? ownerOf(symbol.startsWith("_R") ? v0Path(symbol) : demangle(symbol)) : "sans nom";
  const entry = owners.get(owner) ?? { size: 0, count: 0 };
  entry.size += size;
  entry.count += 1;
  owners.set(owner, entry);
});

const total = bytes.length;
const code = sections.get("code") ?? 0;
const kilo = (size) => `${(size / 1024).toFixed(0).padStart(6)} Ko`;
const share = (size, of) => `${((100 * size) / of).toFixed(1).padStart(5)} %`;

console.log(`${basename(args[0] ?? defaultWasm())} : ${total} octets — ${bodies.length} fonctions (${named} nommées)`);
console.log("\nSections");
for (const [label, size] of [...sections].sort((a, b) => b[1] - a[1]).slice(0, 8)) console.log(`${kilo(size)} ${share(size, total)}  ${label}`);
if (named === 0) {
  console.log("\nAucun nom de fonction : donner le wasm sorti de cargo, pas celui de wasm-bindgen.");
  process.exit(0);
}
console.log(`\nCode, par crate et par domaine du cœur (profondeur ${depth})`);
const ranked = [...owners].sort((a, b) => b[1].size - a[1].size);
for (const [owner, { size, count }] of ranked.slice(0, top)) console.log(`${kilo(size)} ${share(size, code)}  ${String(count).padStart(5)} fn  ${owner}`);
const rest = ranked.slice(top).reduce((sum, [, entry]) => sum + entry.size, 0);
if (rest > 0) console.log(`${kilo(rest)} ${share(rest, code)}            (le reste : ${ranked.length - top} lignes)`);
const coreTotal = ranked.filter(([owner]) => owner.startsWith("tentacle_core")).reduce((sum, [, entry]) => sum + entry.size, 0);
console.log(`\nLe cœur lui-même : ${kilo(coreTotal).trim()} de code (${share(coreTotal, code).trim()}) ; le reste : dépendances, SQLite, bibliothèque standard.`);
