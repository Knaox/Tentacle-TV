#!/usr/bin/env node
// La GARDE des types générés (`packages/core/src/generated/`).
//
// ts-rs écrit UN fichier par type, à son NOM : `<Nom>.ts`. Le nom est donc
// global au cœur, et quatre pièges ne se voient pas à la compilation :
//
//   1. deux types de même nom, dans deux domaines : le dernier écrit écrase
//      l'autre, et un client lit le mauvais ;
//   2. un type renommé ou retiré : son ancien fichier reste dans le dépôt, et
//      un client peut continuer de l'importer ;
//   3. un Rust commité sans ses types : le client compile contre une forme que
//      le moteur ne rend plus (le contenu se compare, pas seulement les noms) ;
//   4. une réponse qui ne porte pas le `type` de son intention (`door-names.mjs`).
//
//   node core/tools/generated-check.mjs      # `check.sh` et `quality.yml` l'appellent
//
// Il écrit les types d'aujourd'hui dans un dossier à part : le dépôt n'est pas touché.
//
// Sort en erreur en nommant les types (et leurs modules) ou les fichiers.
import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { doorNameProblems } from "./door-names.mjs";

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
  const orphans = (existsSync(generated) ? typeFiles(generated) : []).filter((file) => !current.has(file));
  if (orphans.length > 0) {
    console.error("Fichiers générés que plus aucun type ne produit (git rm, et corriger qui les importe) :");
    for (const file of orphans) console.error(`  packages/core/src/generated/${file}`);
    process.exit(1);
  }

  // 3. Une réponse porte le `type` de son intention, et sa charge est sous `data`.
  const door = doorNameProblems(fresh);
  if (door.intents === 0) door.problems.push("aucune intention lue : la forme des types générés a changé (`door-names.mjs`)");
  if (door.problems.length > 0) {
    console.error("Réponses qu'un client typé d'après l'intention ne reconnaît pas (`#[serde(tag, content = \"data\")]`, même nom) :");
    for (const problem of door.problems) console.error(`  ${problem}`);
    process.exit(1);
  }

  // 4. Un type nouveau ou changé dont le fichier n'a pas suivi. Les fins de ligne ne
  //    comptent pas (un checkout de Windows peut les réécrire).
  const text = (directory, file) => readFileSync(join(directory, file), "utf8").replaceAll("\r\n", "\n");
  const missing = produced.filter((file) => !existsSync(join(generated, file)));
  const stale = produced.filter((file) => existsSync(join(generated, file)) && text(generated, file) !== text(fresh, file));
  if (missing.length + stale.length > 0) {
    console.error("Types générés en retard sur le Rust (`cargo test -p tentacle-core export_bindings_`, puis les commiter) :");
    for (const file of missing) console.error(`  packages/core/src/generated/${file} : absent`);
    for (const file of stale) console.error(`  packages/core/src/generated/${file} : périmé`);
    process.exitCode = 1;
  } else console.log(`types générés : ${exported} types exportés, ${produced.length} fichiers, aucun doublon, aucun orphelin, tous à jour ; ${door.intents} intentions, chacune a sa réponse.`);
} finally {
  rmSync(fresh, { recursive: true, force: true });
}
