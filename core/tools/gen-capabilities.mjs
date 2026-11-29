#!/usr/bin/env node
// La table des capacités du cœur, TIRÉE du contrat TypeScript.
//
// Tant que `packages/shared/src/serverCapabilities/serverCapabilities.ts`
// existe, c'est LUI la source (les clés traversent le réseau : elles ne se
// renomment jamais). Ce script en tire `capabilities/table.rs` :
//
//   node core/tools/gen-capabilities.mjs           # écrit le fichier
//   node core/tools/gen-capabilities.mjs --check   # refuse une table en retard
//
// Le jour où le TypeScript est retiré, la table Rust devient la source et ce
// script s'en va avec lui.
//
// Il écrit aussi `core/FEATURES.md` : chaque FONCTION du cœur (`FEATURES` des
// domaines inscrits au registre, `capabilities/features.rs`), ses fournisseurs
// dans l'ordre, et qui la rend sans serveur et avec — lu dans les déclarations
// Rust elles-mêmes, sans compiler (`features.mjs`).
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const source = resolve(root, "packages/shared/src/serverCapabilities/serverCapabilities.ts");
const target = resolve(root, "core/crates/tentacle-core/src/capabilities/table.rs");

// Le fichier ne porte aucun import (c'est un miroir) : Node le lit tel quel.
const { SERVER_CAPABILITIES } = await import(pathToFileURL(source).href);

const rows = Object.entries(SERVER_CAPABILITIES)
  .map(([key, since]) => `    (${JSON.stringify(key)}, ${JSON.stringify(since)}),`)
  .join("\n");

const output = `//! GÉNÉRÉ par \`core/tools/gen-capabilities.mjs\` — ne pas retoucher à la main.
//!
//! La liste FERMÉE des capacités du serveur : clé → version du serveur qui
//! l'apporte (\`since\`), dans l'ordre du contrat. Sa source est encore
//! \`packages/shared/src/serverCapabilities/serverCapabilities.ts\`, où chaque
//! clé est documentée ; les clés traversent le réseau et ne se renomment pas.

/// Clé → version du serveur qui l'apporte, dans l'ordre du contrat.
pub const SERVER_CAPABILITIES: &[(&str, &str)] = &[
${rows}
];
`;

const { featuresTable } = await import(pathToFileURL(resolve(root, "core/tools/features.mjs")).href);
const featuresTarget = resolve(root, "core/FEATURES.md");
const features = featuresTable(root);

if (process.argv.includes("--check")) {
  const current = readFileSync(target, "utf8");
  if (current !== output) {
    console.error("capabilities/table.rs est en retard sur le contrat TypeScript : node core/tools/gen-capabilities.mjs");
    process.exit(1);
  }
  if (!existsSync(featuresTarget) || readFileSync(featuresTarget, "utf8") !== features.text) {
    console.error("core/FEATURES.md est en retard sur les FEATURES des domaines : node core/tools/gen-capabilities.mjs");
    process.exit(1);
  }
  console.log(`capabilities/table.rs à jour (${Object.keys(SERVER_CAPABILITIES).length} clés), core/FEATURES.md à jour (${features.count} fonctions).`);
} else {
  writeFileSync(target, output);
  writeFileSync(featuresTarget, features.text);
  console.log(`capabilities/table.rs écrit (${Object.keys(SERVER_CAPABILITIES).length} clés), core/FEATURES.md écrit (${features.count} fonctions).`);
}
