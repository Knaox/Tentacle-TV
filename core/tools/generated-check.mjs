#!/usr/bin/env node
// La GARDE des types générés (`packages/core/src/generated/`).
//
// ts-rs écrit UN fichier par type, à son NOM : `<Nom>.ts`. Le nom est donc
// global au cœur, et deux pièges ne se voient pas à la compilation :
//
//   1. deux types de même nom, dans deux domaines : le dernier écrit écrase
//      l'autre, et un client lit le mauvais ;
//   2. un type renommé ou retiré : son ancien fichier reste dans le dépôt, et
//      un client peut continuer de l'importer.
//
//   node core/tools/generated-check.mjs      # après `cargo test` (check.sh l'appelle)
//
// Sort en erreur en nommant les types (et leurs modules) ou les fichiers.
import { execFileSync } from "node:child_process";
import { mkdtempSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const generated = resolve(root, "packages/core/src/generated");
const cargo = (args, env = {}) =>
  execFileSync("cargo", ["test", "-p", "tentacle-core", "--lib", "--locked", ...args], {
    cwd: root, encoding: "utf8", env: { ...process.env, ...env }, stdio: ["ignore", "pipe", "pipe"], maxBuffer: 64 * 1024 * 1024,
  });

/** Les fichiers `.ts` d'un dossier, sous-dossiers compris, en chemins relatifs. */
function typeFiles(directory, prefix = "") {
  return readdirSync(join(directory, prefix), { withFileTypes: true }).flatMap((entry) => {
    const path = prefix ? `${prefix}/${entry.name}` : entry.name;
    if (entry.isDirectory()) return typeFiles(directory, path);
    return entry.name.endsWith(".ts") ? [path] : [];
  });
}

// Chaque type exporté a son test `<module>::export_bindings_<nom en minuscules>`.
const modulesByName = new Map();
for (const line of cargo(["--", "--list"]).split("\n")) {
  const match = /^(.*)::export_bindings_(\w+): test$/.exec(line.trim());
  if (!match) continue;
  const [, module, name] = match;
  modulesByName.set(name, [...(modulesByName.get(name) ?? []), module]);
}
const exported = [...modulesByName.values()].reduce((count, modules) => count + modules.length, 0);

// Ce que le Rust d'aujourd'hui produit, dans un dossier à part.
const fresh = mkdtempSync(join(tmpdir(), "tentacle-generated-"));
try {
  cargo(["export_bindings_"], { TS_RS_EXPORT_DIR: fresh });
  const produced = typeFiles(fresh);

  // 1. Deux types qui écrivent le MÊME fichier : il y a alors moins de
  //    fichiers de ce nom que de types qui le portent. (Le même nom dans deux
  //    sous-dossiers — `export_to` — fait deux fichiers : ce n'est pas un doublon.)
  const filesByName = new Map();
  for (const file of produced) {
    const name = file.slice(file.lastIndexOf("/") + 1, -".ts".length).toLowerCase();
    filesByName.set(name, (filesByName.get(name) ?? 0) + 1);
  }
  //    Un type écrit toujours UN fichier : autant de fichiers que de types,
  //    c'est qu'aucun n'en écrase un autre. Le compte fait foi — un type
  //    renommé (`#[ts(rename = "…")]`) garde un test au nom du type Rust et un
  //    fichier au nom rendu : le rapprochement par nom ne sert qu'à DÉSIGNER
  //    les suspects quand le compte ne tombe pas juste.
  if (exported > produced.length) {
    const suspects = [...modulesByName].filter(([name, modules]) => modules.length > (filesByName.get(name) ?? 0));
    console.error(
      `Types générés qui s'écrasent — ${exported} types, ${produced.length} fichiers (préfixer par le domaine, ou \`export_to\`).`,
    );
    console.error("Suspects (un type renommé par `#[ts(rename)]` peut y figurer à tort) :");
    for (const [name, modules] of suspects) console.error(`  ${name} : ${modules.join(", ")}`);
    process.exit(1);
  }

  // 2. Tout fichier du dépôt que le Rust ne produit plus n'a plus de type.
  const current = new Set(produced);
  const orphans = typeFiles(generated).filter((file) => !current.has(file));
  if (orphans.length > 0) {
    console.error("Fichiers générés que plus aucun type ne produit (git rm, et corriger qui les importe) :");
    for (const file of orphans) console.error(`  packages/core/src/generated/${file}`);
    process.exit(1);
  }
  console.log(`types générés : ${exported} types exportés, ${produced.length} fichiers, aucun doublon, aucun orphelin.`);
} finally {
  rmSync(fresh, { recursive: true, force: true });
}
