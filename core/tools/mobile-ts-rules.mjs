#!/usr/bin/env node
// CE QUE LE MOBILE LIT ENCORE DES RÈGLES TYPESCRIPT, dossier par dossier — un nombre qui ne fait que descendre.
//
//   node core/tools/mobile-ts-rules.mjs            # le relevé, et la garde (échoue si un dossier monte)
//   node core/tools/mobile-ts-rules.mjs --write    # abaisse les plafonds à ce qui reste (refuse d'en monter un)
//   node core/tools/mobile-ts-rules.mjs --files octave/offline   # les fichiers d'un dossier, et ce qu'ils prennent
//   node core/tools/mobile-ts-rules.mjs --write --raise          # monte un plafond : à dire dans le message du commit
//
// Le moteur Rust (`core/`) décide pour toutes les apps ; le mobile l'interroge par la porte. Chaque fichier compté ici
// prend encore une règle dans un paquet TypeScript :
// - `api-client` : tout, sauf la porte elle-même (`exports/core.ts`, `exports/coreData.ts` : `useCoreQuery`…) ;
// - `shared` : tout, sauf les textes (`i18n`, licences) ;
// - `offline-core` : tout.
// Un import de TYPE ne compte pas : il disparaît à la compilation et ne décide de rien.
// Ce qui reste en TypeScript EXPRÈS est nommé dans `EXEMPT`, avec sa raison ; tout autre nom compte.
import { existsSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const CEILINGS = join(root, "core/tools/mobile-ts-rules.json");
const SOURCES = ["apps/mobile/src", "apps/mobile/app"];
const DOOR = ["packages/api-client/src/exports/core.ts", "packages/api-client/src/exports/coreData.ts"];
const TEXTS = new Set(["i18n", "initI18n"]);
export const PACKAGES = ["api-client", "shared", "offline-core"];

/**
 * CE QUI RESTE EN TYPESCRIPT, EXPRÈS (vague C, 29/12/2026) : chaque nom, et pourquoi le moteur ne le porte pas. Un nom de plus
 * ici est une décision : sa raison s'écrit avec lui, et « c'était plus vite fait » n'en est pas une.
 */
export const EXEMPT = [
  {
    why: "les jetons du thème : des couleurs, des tailles et des durées que l'écran dessine, pas une décision",
    package: "shared",
    names: [
      "BLUR_INTENSITY", "BORDER", "BRAND", "CTA", "DURATIONS", "EASINGS_BEZIER", "FONT_FAMILY", "FONT_SIZE", "FONT_WEIGHT", "GLOW_VIOLET",
      "LAYOUT", "LETTER_SPACING", "LINE_HEIGHT", "MOTION_PRESETS", "OVERLAY", "RADIUS", "SHADOW_RN", "SPACING", "SPRINGS", "STATUS",
      "STATUS_PAIRS", "SURFACE", "TEXT", "TYPE_PRESETS",
    ],
  },
  {
    why: "l'ouverture animée se décide à la première image, avant que le stockage soit relu, donc avant le moteur",
    package: "shared",
    names: ["BOOT_SOUND_MOBILE_BRIDGE_MARGIN_MS", "FRESH_PROCESS", "bootIntroTurn", "decideBootIntro", "formatIntroFrameReport"],
  },
  { why: "la langue du téléphone, pour les premiers mots de l'app : avant le moteur, qui la reçoit ensuite", package: "shared", names: ["detectLanguage"] },
  {
    why: "le système remet un fichier par une adresse, app fermée : la réécrire en route se fait dans l'instant, avant le moteur ; "
      + "ce sont les noms de paramètres que le natif écrit (`ShareIntake.kt`), aucune règle",
    package: "shared",
    names: ["releaseFileImportPath", "sharedAudioFiles"],
  },
  { why: "des listes de mots et de clés de texte : le moteur dit laquelle, l'app a la phrase", package: "shared", names: ["DB_MIGRATION_COPY", "DESKTOP_ONLY_SETTINGS", "EMOJI_CATEGORIES"] },
  { why: "le nom d'un paramètre dans l'adresse d'un écran de l'app", package: "shared", names: ["DETAIL_SEASON_PARAM"] },
  { why: "« traduire ce message ? » : un indice sur un texte déjà à l'écran, une bulle à la fois, dont rien ne dépend", package: "shared", names: ["isForeignMessage"] },
  {
    why: "du dessin, calculé pendant qu'il se dessine : la vague qui suit le son (à chaque image), une mosaïque en quatre cases, "
      + "une durée en « 3:42 » sur une rangée",
    package: "shared",
    names: ["ENERGY_START", "durationLabel", "newTrack", "playlistCoverLayout", "playlistCoverUrls", "stepEnergy"],
  },
  { why: "la taille d'une pochette selon la place qu'elle occupe, quand son adresse n'est pas venue d'une rangée du moteur", package: "api-client", names: ["releaseArtForPixels"] },
  {
    why: "le doigt sur une rangée ou une carte : lancer, mettre en pause ou dire qu'elle ne se lit pas, sans attendre une réponse. Ce qui "
      + "se lit, le moteur l'a déjà écrit dans la rangée (`playability`) ; `trackPlayability` ne sert qu'à une rangée gardée d'avant lui",
    package: "shared",
    names: ["isUnavailableAlbum", "playTrackGesture", "rowClickAction", "trackPlayability"],
  },
];

const isExempt = (name, one) => EXEMPT.some((group) => group.package === name && group.names.includes(one));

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
export function rulesIn(imports, door) {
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
export const unusedExemptions = (used) => EXEMPT.flatMap((group) => group.names.map((one) => `${group.package}:${one}`)).filter((one) => !used.has(one));

/** Le relevé d'aujourd'hui : `files` (chaque fichier et ses règles) et `counts` (par paquet, par dossier). */
export function survey() {
  const door = new Set(DOOR.flatMap((file) => [...exportedNames(readFileSync(join(root, file), "utf8"))]));
  const files = [];
  const used = new Set();
  const counts = Object.fromEntries(PACKAGES.map((name) => [name, {}]));
  for (const base of SOURCES) {
    for (const path of sources(join(root, base))) {
      const imports = importsOf(readFileSync(path, "utf8"));
      for (const { package: name, names } of imports) for (const one of names) used.add(`${name}:${one}`);
      const rules = rulesIn(imports, door);
      if (Object.keys(rules).length === 0) continue;
      const file = relative(join(root, "apps/mobile/src"), path).split(sep).join("/").replace(/^\.\.\//, "");
      files.push({ file, rules });
      for (const name of Object.keys(rules)) counts[name][folderOf(file)] = (counts[name][folderOf(file)] ?? 0) + 1;
    }
  }
  for (const name of PACKAGES) counts[name] = Object.fromEntries(Object.entries(counts[name]).sort(([a], [b]) => (a < b ? -1 : 1)));
  return { files, counts, used };
}

export const readCeilings = () => JSON.parse(readFileSync(CEILINGS, "utf8"));

function main(argv) {
  const { files, counts } = survey();
  const at = argv.indexOf("--files");
  if (at >= 0) {
    const wanted = argv[at + 1] ?? "";
    for (const { file, rules } of files.filter((one) => folderOf(one.file).startsWith(wanted))) {
      console.log(file);
      for (const [name, names] of Object.entries(rules)) console.log(`    ${name} : ${names.join(", ")}`);
    }
    return 0;
  }
  const ceilings = existsSync(CEILINGS) ? readCeilings() : {};
  const up = rises(ceilings, counts);
  for (const name of PACKAGES) {
    const [now, was] = [total(counts[name]), total(ceilings[name])];
    console.log(`${name.padEnd(13)} ${now} fichier(s)${now < was ? `, ${was - now} de moins que le plafond` : ""}`);
    if (!argv.includes("--write")) for (const [folder, count] of Object.entries(counts[name])) console.log(`    ${String(count).padStart(3)}  ${folder}`);
  }
  if (up.length > 0 && !argv.includes("--raise")) {
    console.error("\nCes dossiers du mobile prennent davantage de règles TypeScript qu'avant :");
    for (const one of up) console.error(`    ${one.package} · ${one.folder} : ${one.was} → ${one.now}`);
    console.error("Une règle nouvelle s'écrit dans le moteur (`core/`) et se lit par la porte (`useCoreQuery`, `useCoreGesture`).");
    console.error(`Les fichiers : node core/tools/mobile-ts-rules.mjs --files <dossier>`);
    return 1;
  }
  if (argv.includes("--write")) writeFileSync(CEILINGS, `${JSON.stringify(counts, null, 2)}\n`);
  return 0;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) process.exit(main(process.argv.slice(2)));
