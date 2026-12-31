// CE QU'UNE APP LIT ENCORE DES RÈGLES TYPESCRIPT, dossier par dossier : le relevé et la garde, communs à toutes les apps. Un
// nombre qui ne fait que descendre.
//
// Le moteur Rust (`core/`) décide pour toutes les apps ; chacune l'interroge par la porte. Chaque fichier compté ici prend
// encore une règle dans un paquet TypeScript :
// - `api-client` : tout, sauf la porte elle-même (`exports/core.ts`, `exports/coreData.ts` : `useCoreQuery`…) ;
// - `shared` : tout, sauf les textes (`i18n`, licences) ;
// - `offline-core` : tout.
// Un import de TYPE ne compte pas : il disparaît à la compilation et ne décide de rien.
//
// Une app a son PROFIL (`mobile-ts-rules.mjs`, `tv-ts-rules.mjs`) : ses dossiers, ses plafonds, et ce qui y reste en TypeScript
// EXPRÈS, chaque nom avec sa raison (`exempt`). Tout autre nom compte.
import { existsSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const DOOR = ["packages/api-client/src/exports/core.ts", "packages/api-client/src/exports/coreData.ts"];
const TEXTS = new Set(["i18n", "initI18n"]);
export const PACKAGES = ["api-client", "shared", "offline-core"];

/**
 * @typedef {object} Profile
 * @property {string} app      Son nom dans les phrases : « du mobile », « de la TV ».
 * @property {string} command  Le fichier qui la contrôle, dans `core/tools`.
 * @property {string} ceilings Ses plafonds, dans `core/tools`.
 * @property {{ dir: string, as: string }[]} sources Ses dossiers ; `as` : le nom sous lequel l'un d'eux se range, vide pour le principal.
 * @property {{ why: string, package: string, names: string[] }[]} exempt Ce qui reste en TypeScript exprès.
 */

/** Le code sans ses commentaires : un nom de paquet cité dans une phrase n'est pas un import. */
const bare = (code) => code.replace(/\/\*[\s\S]*?\*\//g, "").replace(/^\s*\/\/.*$/gm, "");

/** Les noms qu'un fichier réexporte (`export { a, type B } from …`). */
export function exportedNames(code) {
  const lists = [...bare(code).matchAll(/export\s+(?:type\s+)?\{([^}]*)\}/g)].map((found) => found[1]);
  return new Set(lists.flatMap((list) => list.split(",")).map(nameOf).filter(Boolean));
}

const nameOf = (item) => item.trim().replace(/^type\s+/, "").split(/\s+as\s+/)[0];

/** Ce qu'un fichier prend à nos paquets TypeScript, types écartés : `[{ package, path, names }]`. PUR. */
export function importsOf(code) {
  const text = bare(code);
  const found = [];
  const from = /(?:^|\n)\s*(?:import|export)\s+(type\s+)?([^;"']*?)\s*from\s*["']@tentacle-tv\/(api-client|shared|offline-core)([^"']*)["']/g;
  for (const [, typeOnly, clause, name, path] of text.matchAll(from)) {
    if (typeOnly) continue;
    const list = clause.match(/\{([^}]*)\}/)?.[1];
    const items = (list ?? "*").split(",").map((item) => item.trim()).filter(Boolean);
    const names = items.filter((item) => !/^type\s/.test(item)).map(nameOf);
    if (names.length > 0) found.push({ package: name, path, names });
  }
  // `import("…")`, `require("…")`, `import "…"` : le paquet entier.
  const whole = /(?:import\(|require\(|(?:^|\n)\s*import\s+)["']@tentacle-tv\/(api-client|shared|offline-core)([^"']*)["']/g;
  for (const [, name, path] of text.matchAll(whole)) found.push({ package: name, path, names: ["*"] });
  return found;
}

/** Les règles que ces imports prennent : la porte, les textes et ce qui reste exprès ne comptent pas. PUR. */
export function rulesIn(imports, door, exempt = []) {
  const isExempt = (name, one) => exempt.some((group) => group.package === name && group.names.includes(one));
  const rules = {};
  for (const { package: name, path, names } of imports) {
    if (name === "shared" && (path.startsWith("/licenses") || path.startsWith("/i18n"))) continue;
    const kept = names.filter((one) => !(name === "api-client" && door.has(one)) && !(name === "shared" && TEXTS.has(one)) && !isExempt(name, one));
    if (kept.length > 0) (rules[name] ??= []).push(...kept);
  }
  return rules;
}

/** Le dossier où un fichier se compte : les deux premiers niveaux. PUR. */
export function folderOf(file) {
  const parts = file.split("/").slice(0, -1);
  return parts.slice(0, 2).join("/") || ".";
}

/** Les dossiers montés au-dessus de leur plafond : `[{ package, folder, was, now }]`. PUR. */
export function rises(ceilings, counts) {
  const up = [];
  for (const name of PACKAGES) {
    for (const [folder, now] of Object.entries(counts[name] ?? {})) {
      const was = ceilings[name]?.[folder] ?? 0;
      if (now > was) up.push({ package: name, folder, was, now });
    }
  }
  return up;
}

export const total = (folders = {}) => Object.values(folders).reduce((sum, count) => sum + count, 0);

function sources(dir, out = []) {
  if (!existsSync(dir)) return out;
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) sources(path, out);
    else if (/\.tsx?$/.test(name) && !/\.test\.tsx?$/.test(name)) out.push(path);
  }
  return out;
}

/** Les exemptions que plus aucun fichier n'emploie : elles s'en vont. `used` : ce que l'app importe, `paquet:nom`. PUR. */
export const unusedExemptions = (used, exempt) => exempt.flatMap((group) => group.names.map((one) => `${group.package}:${one}`)).filter((one) => !used.has(one));

/** Le relevé d'aujourd'hui : `files` (chaque fichier et ses règles) et `counts` (par paquet, par dossier). */
export function survey(/** @type {Profile} */ { sources: bases, exempt }) {
  const door = new Set(DOOR.flatMap((file) => [...exportedNames(readFileSync(join(root, file), "utf8"))]));
  const files = [];
  const used = new Set();
  const counts = Object.fromEntries(PACKAGES.map((name) => [name, {}]));
  for (const { dir, as } of bases) {
    for (const path of sources(join(root, dir))) {
      const imports = importsOf(readFileSync(path, "utf8"));
      for (const { package: name, names } of imports) for (const one of names) used.add(`${name}:${one}`);
      const rules = rulesIn(imports, door, exempt);
      if (Object.keys(rules).length === 0) continue;
      const file = [as, ...relative(join(root, dir), path).split(sep)].filter(Boolean).join("/");
      files.push({ file, rules });
      for (const name of Object.keys(rules)) counts[name][folderOf(file)] = (counts[name][folderOf(file)] ?? 0) + 1;
    }
  }
  for (const name of PACKAGES) counts[name] = Object.fromEntries(Object.entries(counts[name]).sort(([a], [b]) => (a < b ? -1 : 1)));
  return { files, counts, used };
}

const ceilingsOf = (/** @type {Profile} */ profile) => join(root, "core/tools", profile.ceilings);

export const readCeilings = (/** @type {Profile} */ profile) => JSON.parse(readFileSync(ceilingsOf(profile), "utf8"));

/** Ce qui monte, en phrases ; vide : la garde passe. */
export const complaints = (/** @type {Profile} */ profile) =>
  rises(readCeilings(profile), survey(profile).counts).map((one) => `${one.package} · ${one.folder} : ${one.was} → ${one.now}`);

/** La commande d'une app : son relevé et sa garde. Rend le code de sortie. */
export function run(/** @type {Profile} */ profile, argv) {
  const { files, counts } = survey(profile);
  const at = argv.indexOf("--files");
  if (at >= 0) {
    const wanted = argv[at + 1] ?? "";
    for (const { file, rules } of files.filter((one) => folderOf(one.file).startsWith(wanted))) {
      console.log(file);
      for (const [name, names] of Object.entries(rules)) console.log(`    ${name} : ${names.join(", ")}`);
    }
    return 0;
  }
  const ceilings = existsSync(ceilingsOf(profile)) ? readCeilings(profile) : {};
  const up = rises(ceilings, counts);
  // Un fichier qui prend à deux paquets compte dans chacun, et une fois ici.
  for (const { dir, as } of profile.sources) {
    const mine = files.filter(({ file }) => (as ? file.startsWith(`${as}/`) : !profile.sources.some((other) => other.as && file.startsWith(`${other.as}/`))));
    console.log(`${dir} : ${mine.length} fichier(s) prennent encore une règle TypeScript`);
  }
  for (const name of PACKAGES) {
    const [now, was] = [total(counts[name]), total(ceilings[name])];
    console.log(`${name.padEnd(13)} ${now} fichier(s)${now < was ? `, ${was - now} de moins que le plafond` : ""}`);
    if (!argv.includes("--write")) for (const [folder, count] of Object.entries(counts[name])) console.log(`    ${String(count).padStart(3)}  ${folder}`);
  }
  if (up.length > 0 && !argv.includes("--raise")) {
    console.error(`\nCes dossiers ${profile.app} prennent davantage de règles TypeScript qu'avant :`);
    for (const one of up) console.error(`    ${one.package} · ${one.folder} : ${one.was} → ${one.now}`);
    console.error("Une règle nouvelle s'écrit dans le moteur (`core/`) et se lit par la porte (`useCoreQuery`, `useCoreGesture`).");
    console.error(`Les fichiers : node core/tools/${profile.command} --files <dossier>`);
    return 1;
  }
  if (argv.includes("--write")) writeFileSync(ceilingsOf(profile), `${JSON.stringify(counts, null, 2)}\n`);
  return 0;
}

/** Le fichier d'une app, lancé en commande : il contrôle et sort ; importé par ses essais, il ne fait rien. */
export function runAsCommand(profile, url) {
  if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(url)) process.exit(run(profile, process.argv.slice(2)));
}
