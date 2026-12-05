#!/usr/bin/env node
// Toute clé de texte que le bureau DEMANDE existe dans les tables générées, en français ET en anglais (M-22, vague 4M :
// « music:player.fromDevice » s'affichait brut — la clé vit dans `musicOffline`). Une chasse à l'œil n'en trouve
// qu'une ; ce contrôle les trouve toutes.
//
//   node apps/desktop/tools/i18n-keys-check.mjs            # tout le bureau ; code 1 s'il manque une clé
//   node apps/desktop/tools/i18n-keys-check.mjs <crate>…   # seulement ces crates (ex. tentacle-gpui-octave)
//
// Une clé DEMANDÉE : toute chaîne littérale du Rust de la forme `espace:chemin` dont l'espace existe dans la table
// (un `t!`, un `tr`, une constante, un champ `label_key`…), et le littéral sans espace d'un `t!` ou d'un
// `i18n::tr`/`i18n::tr_with` (l'espace `common`). Elle EXISTE si la table porte la clé, ou l'une de ses formes de
// pluriel (`_one`, `_other`…). Ne comptent pas : un préfixe (`"music:moods."`, `"adminRecommended:rec_"`), une ligne de commentaire, le module
// d'essais en fin de fichier (`#[cfg(test)]` en tête de ligne : ses clés sont souvent factices), une fonction locale
// `tr` qui préfixe son espace. Une clé FABRIQUÉE (`format!`) échappe au contrôle : la garder rare, et l'éprouver par
// un essai.
import { readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");
const CRATES = resolve(root, "apps/desktop/crates");
const TABLES = resolve(CRATES, "tentacle-gpui-kit/src/i18n/generated");
const PLURALS = ["zero", "one", "two", "few", "many", "other"];

const tables = Object.fromEntries(
  ["fr", "en"].map((lang) => [lang, new Set(Object.keys(JSON.parse(readFileSync(join(TABLES, `${lang}.json`), "utf8"))))]),
);
const namespaces = new Set([...tables.fr, ...tables.en].map((key) => key.split(":")[0]));

/** La clé est-elle dans la table, telle quelle ou par une forme de pluriel ? */
export function present(table, key) {
  return table.has(key) || PLURALS.some((form) => table.has(`${key}_${form}`));
}

/** Les clés demandées par un source Rust : `[clé, ligne]`. */
export function requested(full, knownNamespaces) {
  const tests = full.search(/^#\[cfg\(test\)\]\s*\n\s*mod /m);
  // Les commentaires blanchis (même longueur : les numéros de ligne restent justes).
  const source = (tests >= 0 ? full.slice(0, tests) : full).replace(/^[ \t]*\/\/.*$/gm, (line) => " ".repeat(line.length));
  const found = [];
  const lineOf = (index) => source.slice(0, index).split("\n").length;
  for (const match of source.matchAll(/"([a-z][A-Za-z0-9]*):([A-Za-z0-9_][A-Za-z0-9_.-]*)"/g)) {
    const [, namespace, path] = match;
    if (!knownNamespaces.has(namespace) || /[._]$/.test(path)) continue;
    found.push([`${namespace}:${path}`, lineOf(match.index)]);
  }
  for (const match of source.matchAll(/(?:\bt!|\bi18n::tr|\bi18n::tr_with)\(\s*"([A-Za-z][A-Za-z0-9_.]*)"/g)) {
    found.push([`common:${match[1]}`, lineOf(match.index)]);
  }
  return found;
}

function rustFiles(dir, into = []) {
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (name === "target" || name === "generated") continue;
    if (statSync(path).isDirectory()) rustFiles(path, into);
    else if (name.endsWith(".rs")) into.push(path);
  }
  return into;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const only = process.argv.slice(2);
  const crates = readdirSync(CRATES).filter((name) => !only.length || only.includes(name));
  const missing = [];
  let count = 0;
  for (const crate of crates) {
    for (const file of rustFiles(join(CRATES, crate))) {
      for (const [key, line] of requested(readFileSync(file, "utf8"), namespaces)) {
        count += 1;
        const absent = ["fr", "en"].filter((lang) => !present(tables[lang], key));
        if (absent.length) missing.push(`${relative(root, file)}:${line}  ${key}  (absente : ${absent.join(", ")})`);
      }
    }
  }
  if (missing.length) {
    console.error(`i18n : ${missing.length} clé(s) demandée(s) absente(s) des tables générées :`);
    for (const line of missing) console.error(`  ${line}`);
    console.error("Une clé absente s'affiche BRUTE (ou dans l'autre langue). Corriger la clé, ou l'ajouter aux locales");
    console.error("de packages/shared (FR ET EN) puis `node apps/desktop/tools/gen-i18n.mjs`.");
    process.exit(1);
  }
  console.log(`i18n : ${count} demandes de clés, toutes présentes en français et en anglais.`);
}
