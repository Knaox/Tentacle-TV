#!/usr/bin/env node
// La garde du RETRAIT du TypeScript : une règle branchée sur le cœur n'a plus de copie chez les clients.
//
// Chaque axe déclare ses retraits dans `core/tools/retired/<axe>.json` (un fichier par axe : pas de
// conflit de fusion) :
//
//   { "rules": [ { "module": "packages/shared/src/playback/streamPlan.ts",
//                  "symbols": ["planStream"],
//                  "replacedBy": "playback.planStream",
//                  "keptFor": null } ] }
//
// - `keptFor: "clients"` : RIEN n'est encore retiré, des clients tournent sur la règle TypeScript. La
//   règle du cœur existe, la bascule reste à faire ; la garde tient alors le registre au vrai : le
//   module existe et porte encore ces `symbols`. C'est l'état de TOUT le registre depuis la vague 5.0
//   (le registre venait du clone, où le mobile et la TV étaient déjà branchés) ;
// - `keptFor: null` : le module est SUPPRIMÉ (il ne doit plus exister) ;
// - `keptFor: "backend"` : le serveur s'en sert encore (il n'est pas sur le cœur) ; le fichier reste,
//   mais aucun client ne doit plus le nommer ;
// - `keptFor: "web-legacy"` : seul l'ANCIEN web (`apps/web`, gelé pendant la refonte Dioxus) le nomme
//   encore ; le fichier reste jusqu'à la bascule, aucun autre client ne doit plus le nommer.
// Un `module` peut viser une PARTIE de fichier (`….ts#partie`) : le fichier reste, ses `symbols` partent.
// Hors `"clients"`, aucun des `symbols` ne doit paraître dans le code des clients (commentaires,
// tests de parité et types générés exceptés).
import { readFileSync, readdirSync, existsSync, statSync } from "node:fs";
import { join, relative, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const declarations = join(root, "core/tools/retired");

// Le code des CLIENTS : ce qui tourne sur un appareil.
const CLIENT_ROOTS = [
  "apps/web/src",
  "apps/mobile/src",
  "apps/mobile/app",
  "apps/tv/src",
  "packages/api-client/src",
  "packages/tv-core/src",
  "packages/offline-core/src",
  "packages/ui/src",
  "packages/shared/src",
];
const SOURCE = /\.(ts|tsx|js|jsx|mjs)$/;
const KEPT_FOR = ["clients", "backend", "web-legacy"];
/** Un symbole en mot entier (`planStream` ne se trouve pas dans `planStreamed`). */
const symbolPattern = (symbol) => new RegExp(`(^|[^A-Za-z0-9_$])${escapeRegExp(symbol)}([^A-Za-z0-9_$]|$)`);
/** Un nom pris LITTÉRALEMENT dans une expression régulière : tous ses métacaractères échappés. */
const escapeRegExp = (value) => value.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
// L'ancien client web, GELÉ pendant la refonte Dioxus : il garde ses règles TypeScript jusqu'à la
// bascule (il sera retiré entier, et ce qu'il est seul à nommer avec lui).
const WEB_LEGACY = join(root, "apps/web/src");
const SKIPPED = [/\.parity\.test\.ts$/, /\/generated\//, /\/node_modules\//, /\/dist\//];

function listFiles(dir, out = []) {
  if (!existsSync(dir)) return out;
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (name === "node_modules" || name === "dist") continue;
    if (statSync(path).isDirectory()) listFiles(path, out);
    else if (SOURCE.test(name) && !SKIPPED.some((re) => re.test(path))) out.push(path);
  }
  return out;
}

// Retire les commentaires (assez fidèlement pour une garde : une chaîne contenant « // » est rare ici).
function withoutComments(text) {
  return text.replace(/\/\*[\s\S]*?\*\//g, "").replace(/(^|[^:"'`])\/\/.*$/gm, "$1");
}

if (!existsSync(declarations)) {
  console.log("retraits du TypeScript : aucun déclaré.");
  process.exit(0);
}

const rules = [];
for (const name of readdirSync(declarations).filter((n) => n.endsWith(".json")).sort()) {
  const parsed = JSON.parse(readFileSync(join(declarations, name), "utf8"));
  for (const rule of parsed.rules ?? []) rules.push({ ...rule, from: name });
}

const files = CLIENT_ROOTS.flatMap((dir) => listFiles(join(root, dir)));
const texts = new Map(files.map((path) => [path, withoutComments(readFileSync(path, "utf8"))]));
const problems = [];
let pending = 0;

for (const rule of rules) {
  const modulePath = join(root, rule.module);
  if (rule.keptFor === "clients") {
    pending += 1;
    const file = join(root, rule.module.split("#")[0]);
    if (!existsSync(file)) {
      problems.push(`${rule.from} : ${rule.module} est dit gardé pour les clients mais n'existe plus (keptFor: null ?)`);
      continue;
    }
    const text = readFileSync(file, "utf8");
    for (const symbol of rule.symbols ?? []) {
      if (!symbolPattern(symbol).test(text)) problems.push(`${rule.from} : « ${symbol} » n'est plus dans ${rule.module}`);
    }
    continue;
  }
  if (rule.keptFor == null && existsSync(modulePath)) {
    problems.push(`${rule.from} : ${rule.module} est déclaré retiré mais existe encore`);
  }
  if (rule.keptFor != null && !KEPT_FOR.includes(rule.keptFor)) {
    problems.push(`${rule.from} : keptFor vaut null, "clients", "backend" ou "web-legacy", pas ${JSON.stringify(rule.keptFor)}`);
  }
  for (const symbol of rule.symbols ?? []) {
    const pattern = symbolPattern(symbol);
    for (const [path, text] of texts) {
      if (path === modulePath) continue;
      // Gardé pour le serveur ou l'ancien web : le paquet qui le porte peut encore le réexporter.
      if (rule.keptFor != null && path.startsWith(dirname(modulePath))) continue;
      // Gardé pour l'ancien web (`apps/web`, gelé pendant la refonte Dioxus) : lui seul le nomme encore.
      if (rule.keptFor === "web-legacy" && path.startsWith(WEB_LEGACY)) continue;
      if (pattern.test(text)) problems.push(`${rule.from} : « ${symbol} » encore nommé dans ${relative(root, path)}`);
    }
  }
}

if (problems.length > 0) {
  console.error("retraits du TypeScript : le registre et le code ne disent pas la même chose.");
  for (const line of problems) console.error(`  - ${line}`);
  process.exit(1);
}
console.log(
  `retraits du TypeScript : ${rules.length - pending} règle(s) retirée(s), aucune copie chez les clients ; ${pending} encore en service.`,
);
