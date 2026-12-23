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
// Chaque entrée de la liste DIT comment un client JSON obtient la même chose (vague 5.0, le mobile
// n'aura que la porte) — la garde refuse une entrée muette, et une intention que le moteur n'a pas :
//
//  - `{ "intent": "playback.describeProblem" }` (ou une liste) : la même règle, par la porte ; le
//    bureau l'appelle en fonction parce qu'il en a besoin PENDANT le dessin ;
//  - `{ "wire": "…" }`    : rien à demander, la valeur arrive déjà dans une réponse ou un évènement ;
//  - `{ "desktop": "…" }` : propre aux trois bureaux (« A-bureau » de l'audit : fenêtres, mpv, PiP,
//    mise à jour du binaire) — le mobile n'en a pas l'usage ;
//  - `{ "adapter": "…" }` : `network` et `keys` seulement — l'octet ou la clé que chaque app tient.
//
// Un MODULE pris entier (`parental_model`, `flash::self`) porte `members` : chacune des règles que le
// bureau y prend, justifiée de même. Une de plus se voit.
//
//   node apps/desktop/tools/engine-door-check.mjs            # erreur si l'arbre et la liste diffèrent
//   node apps/desktop/tools/engine-door-check.mjs --list     # le relevé complet, avec les lignes, sans erreur
//   node apps/desktop/tools/engine-door-check.mjs --update   # réécrit la liste d'après l'arbre (à relire !)
//
// Un chemin NOUVEAU : passe par une intention (`core/README.md`, « Ajouter une fonction à un domaine »),
// ou ajoute-le à la liste par `--update` et écris sa justification. Un chemin PÉRIMÉ (retiré du
// code, encore dans la liste) se retire de la liste : elle ne doit jamais permettre plus que l'arbre.
//
// Ce qu'elle ne voit PAS : une machine du moteur pilotée par les MÉTHODES d'un type réexporté
// (`WtTransport`, une séance « Toujours là ? ») — l'import est un type ; une règle écrite dans la vue
// sans rien importer (un seuil, une minuterie) ; `tentacle-updater` (pas une vue).
import { existsSync, readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { doorIntents } from "./engine-door-intents.mjs";
import { justificationProblems, summary } from "./engine-door-justify.mjs";
import {
  TEST_FILE, compare, directRules, facadeRules, importsUnder, membersOf, networkUses, storageKeys,
} from "./engine-door-lib.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const crates = resolve(here, "../crates");
const engine = resolve(here, "../../../core/crates/tentacle-core/src");
const allowPath = join(here, "engine-door-allow.json");
const SECTIONS = ["direct", "facade", "network", "keys"];

function* sources(dir) {
  for (const name of readdirSync(dir).sort()) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) yield* sources(path);
    else if (name.endsWith(".rs")) yield path;
  }
}

/** Les fichiers compilés d'un dossier, essais exclus : `[chemin relatif, texte]`. */
const read = (dir, root = dir) =>
  [...sources(dir)]
    .map((path) => [relative(root, path), path])
    .filter(([file]) => !TEST_FILE.test(file))
    .map(([file, path]) => [file, readFileSync(path, "utf8")]);

/** Ce chemin du moteur est-il un MODULE pris entier (`x::self`, `family::parental_model`) ? */
function isModule(path) {
  const file = join(engine, ...path.replace(/::self$/, "").split("::"));
  return existsSync(`${file}.rs`) || existsSync(join(file, "mod.rs"));
}

/** Le relevé de l'arbre : par section, entrée → où (`fichier:ligne`) ; et les règles prises dans chaque module. */
function survey() {
  const found = Object.fromEntries(SECTIONS.map((section) => [section, new Map()]));
  const members = Object.fromEntries(SECTIONS.map((section) => [section, new Map()]));
  const note = (map, entry, where) => map.set(entry, [...(map.get(entry) ?? []), where]);
  const use = (section, entry, names) => {
    const all = members[section].get(entry) ?? new Set();
    for (const name of names) all.add(name);
    members[section].set(entry, all);
  };
  const desktop = readdirSync(crates)
    .filter((name) => name.startsWith("tentacle-gpui"))
    .flatMap((crate) => read(join(crates, crate, "src"), crates).map(([file, text]) => ({ crate, file, text })));
  for (const { crate, file, text } of desktop) {
    for (const { path, line } of directRules(text)) note(found.direct, `${crate} ${path}`, `${file}:${line}`);
    for (const { path, local } of importsUnder(text, "tentacle_core")) {
      if (isModule(path) && found.direct.has(`${crate} ${path}`)) use("direct", `${crate} ${path}`, membersOf(text, local));
    }
    for (const name of networkUses(text)) note(found.network, `${file} ${name}`, file);
    for (const { key, line } of storageKeys(text)) note(found.keys, `${crate} ${key}`, `${file}:${line}`);
  }
  for (const [file, text] of read(join(crates, "tentacle-client", "src", "types"), crates)) {
    for (const { path, line } of facadeRules(text)) note(found.facade, path, `${file}:${line}`);
    // Un module offert aux vues : ce qu'elles y prennent, sous le nom que la façade lui donne.
    for (const { path, local } of importsUnder(text, "tentacle_core")) {
      if (!isModule(path) || !found.facade.has(path)) continue;
      use("facade", path, []);
      for (const view of desktop) {
        for (const held of importsUnder(view.text, "tentacle_client")) {
          if (held.path === local) use("facade", path, membersOf(view.text, held.local));
        }
        use("facade", path, membersOf(view.text, `tentacle_client::${local}`));
        for (const held of importsUnder(view.text, "tentacle_client")) {
          if (held.path.startsWith(`${local}::`)) use("facade", path, membersOf(`x::${held.path};`, `x::${local}`));
        }
      }
    }
  }
  return { found, members };
}

const readAllowed = () => (existsSync(allowPath) ? JSON.parse(readFileSync(allowPath, "utf8")) : {});

const { found, members } = survey();
const allowed = readAllowed();
const mode = process.argv.includes("--update") ? "update" : process.argv.includes("--list") ? "list" : "check";

if (mode === "list") {
  for (const section of SECTIONS) {
    console.log(`\n## ${section} (${found[section].size})`);
    for (const [entry, places] of [...found[section]].sort()) {
      const { members: held, ...how } = allowed[section]?.[entry] ?? {};
      console.log(`${entry}  ${JSON.stringify(how)}\n    ${[...new Set(places)].join("\n    ")}`);
      for (const [name, why] of Object.entries(held ?? {})) console.log(`    · ${name}  ${JSON.stringify(why)}`);
    }
  }
  process.exit(0);
}

if (mode === "update") {
  const next = { "//": allowed["//"] };
  for (const section of SECTIONS) {
    next[section] = {};
    for (const entry of [...found[section].keys()].sort()) {
      const before = allowed[section]?.[entry] ?? {};
      const held = members[section].get(entry);
      next[section][entry] = held
        ? { members: Object.fromEntries([...held].sort().map((name) => [name, before.members?.[name] ?? {}])) }
        : before;
    }
  }
  // Une justification par ligne : le diff de la liste se relit.
  const text = JSON.stringify(next, null, 2).replace(/\{\s*("(?:intent|wire|desktop|adapter)": (?:"[^"\n]*"|\[[^\]]*\]))\s*\}/g, (_, body) => `{ ${body.replace(/\s*\n\s*/g, " ")} }`);
  writeFileSync(allowPath, `${text}\n`);
  console.log(`liste réécrite : ${SECTIONS.map((section) => `${section} ${found[section].size}`).join(", ")}`);
  process.exit(0);
}

const problems = [];
for (const section of SECTIONS) {
  const { added, stale } = compare(found[section].keys(), Object.keys(allowed[section] ?? {}));
  for (const entry of added) problems.push(`[${section}] NOUVEAU : ${entry}\n    ${[...new Set(found[section].get(entry))].join("\n    ")}`);
  for (const entry of stale) problems.push(`[${section}] PÉRIMÉ (plus dans le code, à retirer de la liste) : ${entry}`);
}
problems.push(...justificationProblems(allowed, members, doorIntents(read(engine))));
if (problems.length > 0) {
  console.error(problems.join("\n"));
  console.error(`\n${problems.length} écart(s) avec apps/desktop/tools/engine-door-allow.json.`);
  console.error("Une règle se demande au moteur par une intention : la TV et le mobile n'auront que la porte.");
  console.error("Si le chemin de côté est voulu : `--update`, écris comment un client JSON l'obtient, relis le diff.");
  process.exit(1);
}
console.log(`porte du moteur : ${SECTIONS.map((section) => `${section} ${found[section].size}`).join(", ")} — ${summary(allowed)}`);
