#!/usr/bin/env node
// Le texte du bureau GPUI a UNE source : les locales TypeScript de `packages/shared/src/i18n/locales/{fr,en}/`.
// Ce script les lit (esbuild, en mémoire) et écrit la table aplatie que le kit embarque :
// `apps/desktop/crates/tentacle-gpui-kit/src/i18n/generated/{fr,en}.json`, une clé `espace:chemin.de.la.clé` par
// ligne (une retouche = une ligne de diff).
//
//   node apps/desktop/tools/gen-i18n.mjs           # régénère
//   node apps/desktop/tools/gen-i18n.mjs --check   # refuse une table qui n'est plus celle des locales
//
// Un texte nouveau : sa clé dans les locales TS (FR ET EN), puis ce script. Les clés ne se renomment jamais (elles
// traversent : i18n des clients livrés). Ramené le 05/12/2026 (vague 4M, M-22) du clone retiré `Tentacle-Coeur`
// (`ui/tools/gen-i18n.mjs`), où il était resté : le dépôt n'avait plus de quoi régénérer ses propres tables.
// Le contrôle des clés DEMANDÉES par le bureau : `i18n-keys-check.mjs`.
//
// Les clés HÉRITÉES : la table a été produite depuis les locales du clone, qui portaient des espaces que celles du
// dépôt n'ont pas (encore) — `appUpdate`, `desktopShell`, `extensionViews`, `familyDirect`, une partie d'`about`…
// (301 clés au 05/12). Régénérer depuis les seules locales du dépôt les aurait EFFACÉES, et le bureau les aurait
// affichées brutes. Une clé de la table absente des locales est donc GARDÉE telle quelle et comptée ; une clé des
// locales gagne toujours. Elle ne disparaît qu'une fois portée dans les locales du dépôt (ou retirée à la main,
// sciemment, de la table).
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { build } from "esbuild";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");
const LOCALES = resolve(root, "packages/shared/src/i18n/locales");
const OUT = resolve(root, "apps/desktop/crates/tentacle-gpui-kit/src/i18n/generated");
const LANGUAGES = ["fr", "en"];
const check = process.argv.includes("--check");

/** Le module `locales/<langue>/index.ts`, évalué : `{ espace: { clé: texte } }`. */
async function loadLocale(language) {
  const result = await build({
    entryPoints: [resolve(LOCALES, language, "index.ts")],
    bundle: true,
    write: false,
    format: "esm",
    platform: "neutral",
    logLevel: "silent",
  });
  const source = Buffer.from(result.outputFiles[0].text).toString("base64");
  return (await import(`data:text/javascript;base64,${source}`)).default;
}

/** `{ a: { b: "x" } }` → `[["a.b", "x"]]` ; un tableau compte ses rangs (`a.0`). */
function flatten(value, prefix, into) {
  if (typeof value === "string") {
    into.push([prefix, value]);
  } else if (value && typeof value === "object") {
    for (const [key, child] of Object.entries(value)) flatten(child, prefix ? `${prefix}.${key}` : key, into);
  }
  return into;
}

function render(entries) {
  const lines = entries.map(([key, text]) => `${JSON.stringify(key)}:${JSON.stringify(text)}`);
  return `{\n${lines.join(",\n")}\n}\n`;
}

let stale = 0;
const keySets = {};
for (const language of LANGUAGES) {
  const namespaces = await loadLocale(language);
  const entries = [];
  for (const [namespace, table] of Object.entries(namespaces)) {
    for (const [key, text] of flatten(table, "", [])) entries.push([`${namespace}:${key}`, text]);
  }
  const file = resolve(OUT, `${language}.json`);
  let current = "";
  try {
    current = readFileSync(file, "utf8");
  } catch {}
  const fromLocales = new Set(entries.map(([key]) => key));
  const inherited = Object.entries(current ? JSON.parse(current) : {}).filter(([key]) => !fromLocales.has(key));
  entries.push(...inherited);
  entries.sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0));
  keySets[language] = new Set(entries.map(([key]) => key));
  if (inherited.length) console.log(`i18n : ${language} — ${inherited.length} clés héritées gardées (absentes des locales)`);
  const text = render(entries);
  if (check) {
    if (current !== text) {
      console.error(`i18n : ${file} n'est plus celle des locales — node apps/desktop/tools/gen-i18n.mjs`);
      stale += 1;
    }
  } else {
    mkdirSync(OUT, { recursive: true });
    writeFileSync(file, text);
    console.log(`i18n : ${language} — ${entries.length} textes`);
  }
}
const onlyFr = [...keySets.fr].filter((key) => !keySets.en.has(key)).length;
const onlyEn = [...keySets.en].filter((key) => !keySets.fr.has(key)).length;
if (onlyFr || onlyEn) {
  console.warn(
    `i18n : ${onlyFr} clés en français seulement, ${onlyEn} en anglais seulement (repli : l'autre langue).`,
  );
}
process.exit(stale ? 1 : 0);
