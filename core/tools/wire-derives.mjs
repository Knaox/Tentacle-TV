#!/usr/bin/env node
// LES MESSAGES DU CŒUR, RELISIBLES DANS LES DEUX SENS — l'outil du chantier « façade complète ».
//
// Aujourd'hui une intention ne sait que se LIRE (`Deserialize`), une réponse et un évènement ne
// savent que s'ÉCRIRE (`Serialize`) : la porte JSON n'en demande pas plus. Un client Rust qui n'est
// pas dans le même processus que le moteur (le web : le moteur dans un Worker ; le bureau : le
// moteur sur son fil) doit ÉCRIRE ses intentions et RELIRE les réponses. Cet outil pose la dérivation
// qui manque sur chaque type du moteur — mécaniquement, de façon REJOUABLE (après chaque fusion) :
//
//   node core/tools/wire-derives.mjs            # le relevé : ce qui manque, par domaine (ne touche à rien)
//   node core/tools/wire-derives.mjs --write    # pose les dérivations et les imports serde
//   node core/tools/wire-derives.mjs --check    # le contrôle (`check.sh`) : échoue s'il en manque une
//
// Ce qu'il fait :
//  - `#[derive(… Serialize …)]` sans `Deserialize` → l'ajoute ; `Deserialize` sans `Serialize` → l'ajoute ;
//  - l'import `use serde::…` du fichier suit ;
//  - un champ à TEXTE FIXE (`&'static str`, ou toute forme qui en contient — option, liste, tableau,
//    couple, table, variante en n-uplet) d'un type relisible reçoit
//    `#[serde(deserialize_with = "crate::wire::fixed")]` : ces textes sont des codes de listes fermées,
//    relus par une table qui ne garde chaque texte qu'une fois ; `&'static str` s'y écrit
//    `crate::wire::FixedStr` (le même type : serde prendrait `&str` pour un emprunt du JSON) ;
//  - un type écrit ou relu À LA MAIN (`impl Serialize for …`) n'est pas touché.
// Ce qu'il ne fait PAS (le compilateur le dit, type par type) : une écriture faite à la main
// (`impl Serialize for …`), un type générique à durée de vie empruntée, une énumération sans étiquette
// dont deux variantes se relisent pareil.
import { readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(fileURLToPath(new URL("../..", import.meta.url)));
const source = join(root, "core/crates/tentacle-core/src");
const write = process.argv.includes("--write");

/** Les fichiers du moteur, hors essais. */
function files(directory) {
  return readdirSync(directory).flatMap((name) => {
    const path = join(directory, name);
    if (statSync(path).isDirectory()) return /^(tests?|testing)$/.test(name) ? [] : files(path);
    if (!name.endsWith(".rs") || /(^|_)tests?(_|\.)|testing|_bench/.test(name)) return [];
    return [path];
  });
}

const DERIVE = /#\[derive\(([^\]]*?)\)\]/gs;
const has = (list, name) => list.some((item) => item === name || item === `serde::${name}`);

/** Les fichiers où l'outil ne pose rien : la macro des modèles Jellyfin relit elle-même (lecture tolérante). */
const SKIPPED = new Set(["jellyfin/models/lenient.rs"]);

/** Les types dont l'écriture ou la relecture est faite À LA MAIN quelque part dans le moteur. */
function manualImpls(paths) {
  const manual = { Serialize: new Set(), Deserialize: new Set() };
  for (const path of paths) {
    for (const match of readFileSync(path, "utf8").matchAll(/impl(?:<[^>]*>)? (?:serde::)?(Serialize|Deserialize)(?:<'de>)? for (\w+)/g)) {
      manual[match[1]].add(match[2]);
    }
  }
  return manual;
}

/** Le nom du type que cette dérivation habille (la première ligne `struct`/`enum` qui suit). */
function typeAfter(text, from) {
  const match = /^\s*(?:pub(?:\([a-z]+\))? )?(?:struct|enum) (\w+)/m.exec(text.slice(from));
  return match ? match[1] : null;
}

/** Ajoute la dérivation qui manque ; rend le texte, et ce qui a été ajouté. */
function completeDerives(text, added, manual) {
  return text.replace(DERIVE, (whole, inner, offset) => {
    const list = inner.split(",").map((item) => item.trim()).filter(Boolean);
    const [ser, de] = [has(list, "Serialize"), has(list, "Deserialize")];
    if (ser === de) return whole;
    const missing = ser ? "Deserialize" : "Serialize";
    // Déjà écrit ou relu à la main : la dérivation ferait doublon.
    if (manual[missing].has(typeAfter(text, offset + whole.length))) return whole;
    added[missing] += 1;
    // À côté de sa jumelle : l'ordre des autres dérivations ne bouge pas.
    const at = list.findIndex((item) => item === (ser ? "Serialize" : "Deserialize") || item === `serde::${ser ? "Serialize" : "Deserialize"}`);
    const prefix = list[at].startsWith("serde::") ? "serde::" : "";
    list.splice(ser ? at + 1 : at, 0, `${prefix}${missing}`);
    return `#[derive(${list.join(", ")})]`;
  });
}

/** L'import serde du fichier porte les deux noms. */
function completeImport(text) {
  if (/use serde::\{[^}]*\}/.test(text)) {
    return text.replace(/use serde::\{([^}]*)\};/, (whole, inner) => {
      const names = inner.split(",").map((name) => name.trim()).filter(Boolean);
      for (const name of ["Deserialize", "Serialize"]) if (!names.includes(name)) names.push(name);
      return `use serde::{${names.sort().join(", ")}};`;
    });
  }
  return text.replace(/use serde::(Serialize|Deserialize);/, "use serde::{Deserialize, Serialize};");
}

/**
 * Les champs à TEXTE FIXE d'un type relisible (`&'static str`, et toute forme qui en contient : option,
 * liste, tableau, couple, table) : relus par `crate::wire::fixed`. Seulement DANS un type qui dérive
 * `Deserialize` — une table de constantes du moteur n'est pas un message.
 */
const FIELD = /^(\s*)((?:pub(?:\([a-z]+\))? )?(?:r#)?[a-z_0-9]+: )(.*&'static str.*?)(,?\s*)$/;
const VARIANT = /^(\s+[A-Z]\w*\()(.*&'static str.*)(\),\s*)$/;
/** Une variante à champs nommés écrite sur UNE ligne : `Refused { code: &'static str },`. */
const INLINE = /^(\s+[A-Z]\w*\s*\{\s*)(.*&'static str.*?)(\s*\},?\s*)$/;
const READER = 'deserialize_with = "crate::wire::fixed"';
/** `&'static str` (seul, ou dans une option) : serde y verrait un emprunt du JSON — l'alias `FixedStr` le lui cache. */
const aliased = (type) => type.replace(/^(Option<)?&'static str(>?)$/, "$1crate::wire::FixedStr$2");
/** Les éléments d'un n-uplet, coupés aux virgules de premier niveau. */
function tupleParts(inner) {
  const parts = [];
  let [depth, start] = [0, 0];
  for (let at = 0; at < inner.length; at += 1) {
    if ("<([".includes(inner[at])) depth += 1;
    else if (">)]".includes(inner[at])) depth -= 1;
    else if (inner[at] === "," && depth === 0) { parts.push(inner.slice(start, at)); start = at + 1; }
  }
  return [...parts, inner.slice(start)].map((part) => part.trim()).filter(Boolean);
}
function staticFields(text, counts) {
  const lines = text.split("\n");
  const out = [];
  let [pending, inType] = [false, false];
  for (let index = 0; index < lines.length; index += 1) {
    const line = lines[index];
    if (/^\s*#\[derive\(/.test(line)) pending = /Deserialize/.test(line);
    else if (/^\s*(?:pub(?:\([a-z]+\))? )?(?:struct|enum) \w+/.test(line)) [inType, pending] = [pending, false];
    else if (/^\}/.test(line)) inType = false;
    const field = inType ? FIELD.exec(line) : null;
    const variant = inType && !line.includes("deserialize_with") ? VARIANT.exec(line) : null;
    const inline = inType && !line.includes("deserialize_with") ? INLINE.exec(line) : null;
    if (field && !/deserialize_with/.test(lines[index - 1] ?? "")) {
      counts.staticFields += 1;
      // Un champ facultatif absent du JSON vaut « rien » (`skip_serializing_if` à l'écriture).
      const lead = field[3].startsWith("Option<") ? "default, " : "";
      out.push(`${field[1]}#[serde(${lead}${READER})]`);
      out.push(`${field[1]}${field[2]}${aliased(field[3])}${field[4]}`);
    } else if (inline) {
      counts.staticFields += 1;
      const parts = tupleParts(inline[2]).map((part) => {
        const [, name, type] = /^((?:r#)?[a-z_0-9]+: )(.*)$/.exec(part) ?? [];
        if (!type || !type.includes("&'static str")) return part;
        return `#[serde(${type.startsWith("Option<") ? "default, " : ""}${READER})] ${name}${aliased(type)}`;
      });
      out.push(`${inline[1]}${parts.join(", ")}${inline[3]}`);
    } else if (variant) {
      counts.staticFields += 1;
      const parts = tupleParts(variant[2]).map((part) => (part.includes("&'static str") ? `#[serde(${READER})] ${aliased(part)}` : part));
      out.push(`${variant[1]}${parts.join(", ")}${variant[3]}`);
    } else out.push(line);
  }
  return out.join("\n");
}

const totals = { Serialize: 0, Deserialize: 0, staticFields: 0, files: 0, manual: [] };
const byDomain = new Map();
const all = files(source);
const manual = manualImpls(all);
for (const path of all) {
  const before = readFileSync(path, "utf8");
  // Toujours avec des « / » : sous Windows, `relative` rend des « \ » et `SKIPPED` ne reconnaissait rien.
  const name = relative(source, path).split("\\").join("/");
  if (!/serde/.test(before) || SKIPPED.has(name)) continue;
  const added = { Serialize: 0, Deserialize: 0 };
  const counts = { staticFields: 0 };
  // Les essais rangés en fin de fichier (`#[cfg(test)] mod tests { … }`) ne sont pas des messages.
  const cut = before.search(/^#\[cfg\(test\)\]\s*\n\s*(?:pub(?:\([a-z]+\))? )?mod \w+ \{/m);
  const [head, tail] = cut < 0 ? [before, ""] : [before.slice(0, cut), before.slice(cut)];
  let text = completeDerives(head, added, manual);
  // Un type relisible : ses textes fixes passent par la table.
  text = staticFields(text, counts);
  if (added.Serialize + added.Deserialize > 0) text = completeImport(text);
  text += tail;
  for (const match of before.matchAll(/impl(?:<[^>]*>)? (?:serde::)?(Serialize|Deserialize)(?:<'de>)? for (\w+)/g)) totals.manual.push(`${name} : ${match[1]} pour ${match[2]}`);
  if (text === before) continue;
  totals.files += 1;
  totals.Serialize += added.Serialize;
  totals.Deserialize += added.Deserialize;
  totals.staticFields += counts.staticFields;
  const domain = name.split("/")[0];
  const row = byDomain.get(domain) ?? { Serialize: 0, Deserialize: 0, staticFields: 0, files: 0 };
  row.Serialize += added.Serialize; row.Deserialize += added.Deserialize; row.staticFields += counts.staticFields; row.files += 1;
  byDomain.set(domain, row);
  if (write) writeFileSync(path, text);
}

console.log(write ? "Dérivations posées." : "Relevé (rien n'est écrit ; --write pour poser).");
console.log(`  ${totals.files} fichiers ; + ${totals.Deserialize} Deserialize (réponses, évènements, modèles) ; + ${totals.Serialize} Serialize (intentions, entrées) ; ${totals.staticFields} champs « &'static str » à relire par la table`);
console.log("  par domaine (fichiers · +Deserialize · +Serialize · textes fixes) :");
for (const [domain, row] of [...byDomain].sort((a, b) => b[1].Deserialize + b[1].Serialize - a[1].Deserialize - a[1].Serialize)) {
  console.log(`    ${domain.padEnd(18)} ${String(row.files).padStart(4)} · ${String(row.Deserialize).padStart(4)} · ${String(row.Serialize).padStart(4)} · ${String(row.staticFields).padStart(3)}`);
}
console.log(`  écrits ou relus à la main (${totals.manual.length}) — leur jumelle se fait à la main aussi, si un message les porte :`);
for (const line of totals.manual.slice(0, 40)) console.log(`    ${line}`);
if (process.argv.includes("--check") && totals.files > 0) {
  console.error("Des messages du cœur ne se relisent pas dans les deux sens : node core/tools/wire-derives.mjs --write, puis cargo fmt.");
  process.exit(1);
}
