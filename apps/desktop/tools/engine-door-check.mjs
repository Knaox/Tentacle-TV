#!/usr/bin/env node
// La garde « LE MOTEUR NE SE JOINT QUE PAR LA PORTE » (vague 4K, audit du moteur partagé).
//
// Demain la TV et le mobile parleront au moteur (`core/`) par sa porte JSON — `ask(intention) → réponse`,
// des évènements — et par elle SEULE. Tout ce que le bureau obtient autrement, ils ne l'auront pas : ils
// le réécriront, donc ils divergeront. Cette garde tient la LISTE FERMÉE de ces chemins de côté
// (`engine-door-allow.json`) ; elle ne juge pas ceux d'aujourd'hui, elle refuse qu'il en naisse un de
// plus sans qu'on l'écrive :
//
//  - `direct`  : une règle du moteur appelée en FONCTION depuis une crate du bureau (`tentacle_core::…`
//                qui n'est pas un type : fonction, module pris entier, constante) ;
//  - `facade`  : une règle ou une constante du moteur que la façade (`tentacle-client/src/types/`)
//                réexporte aux vues — son en-tête dit pourtant « jamais une fonction » ;
//  - `network` : un fichier du bureau qui ouvre lui-même le réseau ou une base (reqwest, sockets…) ;
//  - `keys`    : une clé de stockage `tentacle_*` écrite en toutes lettres dans une crate du bureau —
//                la clé et le FORMAT de sa valeur se décident alors hors du moteur.
//
//   node apps/desktop/tools/engine-door-check.mjs            # erreur si l'arbre et la liste diffèrent
//   node apps/desktop/tools/engine-door-check.mjs --list     # le relevé complet, avec les lignes, sans erreur
//   node apps/desktop/tools/engine-door-check.mjs --update   # réécrit la liste d'après l'arbre (à relire !)
//
// Un chemin NOUVEAU : passe par une intention (`core/README.md`, « Ajouter une fonction à un domaine »),
// ou ajoute-le à la liste en sachant ce qu'il coûtera à la TV et au mobile. Un chemin PÉRIMÉ (retiré du
// code, encore dans la liste) se retire de la liste : elle ne doit jamais permettre plus que l'arbre.
//
// Ce qu'elle ne voit PAS : une machine du moteur pilotée par les MÉTHODES d'un type réexporté
// (`WtTransport`, une séance « Toujours là ? ») — l'import est un type ; une règle écrite dans la vue
// sans rien importer (un seuil, une minuterie) ; `tentacle-updater` (pas une vue).
import { readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { TEST_FILE, compare, directRules, facadeRules, kindOf, networkUses, storageKeys } from "./engine-door-lib.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const crates = resolve(here, "../crates");
const allowPath = join(here, "engine-door-allow.json");
const SECTIONS = ["direct", "facade", "network", "keys"];

function* sources(dir) {
  for (const name of readdirSync(dir).sort()) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) yield* sources(path);
    else if (name.endsWith(".rs")) yield path;
  }
}

/** Le relevé de l'arbre : par section, entrée → où (`fichier:ligne`, pour `--list`). */
function survey() {
  const found = Object.fromEntries(SECTIONS.map((section) => [section, new Map()]));
  const note = (section, entry, where) => {
    const places = found[section].get(entry) ?? [];
    places.push(where);
    found[section].set(entry, places);
  };
  for (const crate of readdirSync(crates).filter((name) => name.startsWith("tentacle-gpui")).sort()) {
    for (const path of sources(join(crates, crate, "src"))) {
      const file = relative(crates, path);
      if (TEST_FILE.test(file)) continue;
      const text = readFileSync(path, "utf8");
      for (const use of directRules(text)) note("direct", `${crate} ${use.path}`, `${file}:${use.line}`);
      for (const name of networkUses(text)) note("network", `${file} ${name}`, file);
      for (const use of storageKeys(text)) note("keys", `${crate} ${use.key}`, `${file}:${use.line}`);
    }
  }
  for (const path of sources(join(crates, "tentacle-client", "src", "types"))) {
    const file = relative(crates, path);
    for (const use of facadeRules(readFileSync(path, "utf8"))) note("facade", use.path, `${file}:${use.line}`);
  }
  return found;
}

function readAllowed() {
  try {
    return JSON.parse(readFileSync(allowPath, "utf8"));
  } catch {
    return {};
  }
}

const found = survey();
const allowed = readAllowed();
const mode = process.argv.includes("--update") ? "update" : process.argv.includes("--list") ? "list" : "check";

if (mode === "list") {
  for (const section of SECTIONS) {
    console.log(`\n## ${section} (${found[section].size})`);
    for (const [entry, places] of [...found[section]].sort()) console.log(`${entry}\n    ${[...new Set(places)].join("\n    ")}`);
  }
  process.exit(0);
}

if (mode === "update") {
  const next = { "//": allowed["//"] ?? "Liste FERMÉE de la garde engine-door-check.mjs : ce que le bureau obtient du moteur hors de sa porte. Écrite par --update, relue par un humain." };
  for (const section of SECTIONS) {
    next[section] = {};
    for (const entry of [...found[section].keys()].sort()) {
      const kind = section === "direct" || section === "facade" ? kindOf(entry.split(" ").pop()) : "";
      next[section][entry] = allowed[section]?.[entry] ?? kind;
    }
  }
  writeFileSync(allowPath, `${JSON.stringify(next, null, 2)}\n`);
  console.log(`liste réécrite : ${SECTIONS.map((section) => `${section} ${found[section].size}`).join(", ")}`);
  process.exit(0);
}

const problems = [];
for (const section of SECTIONS) {
  const { added, stale } = compare(found[section].keys(), Object.keys(allowed[section] ?? {}));
  for (const entry of added) problems.push(`[${section}] NOUVEAU : ${entry}\n    ${[...new Set(found[section].get(entry))].join("\n    ")}`);
  for (const entry of stale) problems.push(`[${section}] PÉRIMÉ (plus dans le code, à retirer de la liste) : ${entry}`);
}
if (problems.length > 0) {
  console.error(problems.join("\n"));
  console.error(`\n${problems.length} écart(s) avec apps/desktop/tools/engine-door-allow.json.`);
  console.error("Une règle se demande au moteur par une intention : la TV et le mobile n'auront que la porte.");
  console.error("Si le chemin de côté est voulu : `--update`, puis relis le diff de la liste (il se commite avec le code).");
  process.exit(1);
}
console.log(`porte du moteur : ${SECTIONS.map((section) => `${section} ${found[section].size}`).join(", ")} — aucun chemin de côté nouveau`);
