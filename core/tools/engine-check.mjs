#!/usr/bin/env node
// La preuve que LE PAQUET LIVRÉ PORTE LE MOTEUR, et avec la connexion directe voulue. Sans elle, une app construite sans sa
// bibliothèque partirait chez les testeurs : elle s'ouvre, et rien de ce qui passe par le moteur ne répond.
//
//   node core/tools/engine-check.mjs app-release.aab --abis arm64-v8a,armeabi-v7a --direct false
//   node core/tools/engine-check.mjs TentacleTV.ipa --direct true
//
// La marque est posée par le moteur lui-même (`tentacle-core-native`, `runtime.rs` › BUILD_MARK) : elle survit au retrait des
// symboles. Android : une bibliothèque par ABI demandée, et la classe que la bibliothèque appelle par son nom. Apple :
// l'exécutable de l'app, où le moteur est lié. Zéro dépendance. Essais : engine-check.test.mjs.
import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const MARK = "tentacle-engine:jellyfin-direct=";

/** Ce que porte un binaire : `null` sans moteur, sinon l'état de la connexion directe (`mixed` : deux moteurs, jamais bon). */
export function engineIn(bytes) {
  const on = bytes.includes(`${MARK}on;`);
  const off = bytes.includes(`${MARK}off;`);
  if (!on && !off) return null;
  return on && off ? { direct: "mixed" } : { direct: on };
}

/** Le défaut d'un binaire, ou `null`. `direct` : ce qu'on attend, `undefined` pour ne rien exiger. */
export function engineProblem(engine, direct) {
  if (!engine) return "aucun moteur dedans";
  if (engine.direct === "mixed") return "deux moteurs différents dedans";
  if (direct !== undefined && engine.direct !== direct) {
    return `connexion directe ${engine.direct ? "allumée" : "éteinte"}, attendue ${direct ? "allumée" : "éteinte"}`;
  }
  return null;
}

function files(directory) {
  return readdirSync(directory, { withFileTypes: true }).flatMap((entry) => {
    const path = join(directory, entry.name);
    return entry.isDirectory() ? files(path) : [path];
  });
}

/** Déballe un paquet le temps d'un travail ; un dossier se lit sur place. */
function opened(target, patterns, work) {
  if (statSync(target).isDirectory()) return work(target);
  const out = mkdtempSync(join(tmpdir(), "tentacle-engine-"));
  try {
    execFileSync("unzip", ["-q", "-o", target, ...patterns, "-d", out], { stdio: ["ignore", "ignore", "pipe"] });
    return work(out);
  } finally {
    rmSync(out, { recursive: true, force: true });
  }
}

function checkAndroid(target, { abis, direct }) {
  return opened(target, ["*libtentacle_core.so", "*.dex"], (root) => {
    const all = files(root);
    const libraries = abis.map((abi) => {
      const path = all.find((file) => file.endsWith(join("lib", abi, "libtentacle_core.so")));
      return { name: `${abi}/libtentacle_core.so`, problem: path ? engineProblem(engineIn(readFileSync(path)), direct) : "absente" };
    });
    // Le nom que la bibliothèque cherche à l'exécution : R8 l'aurait changé sans ses règles.
    const bridge = all.some((file) => file.endsWith(".dex") && readFileSync(file).includes("Lcom/tentacletv/core/TentacleCoreBridge;"));
    return [...libraries, { name: "com.tentacletv.core.TentacleCoreBridge", problem: bridge ? null : "absente (R8 ?)" }];
  });
}

/** Un binaire d'Apple, 64 bits ou à plusieurs architectures. */
function isMachO(path) {
  if (!statSync(path).isFile()) return false;
  const magic = readFileSync(path).subarray(0, 4).toString("hex");
  return magic === "cffaedfe" || magic === "cafebabe";
}

function checkApple(target, { direct }) {
  return opened(target, ["Payload/*.app/*"], (root) => {
    const app = root.endsWith(".app") ? root : files(root).map((file) => file.match(/^.*?\.app(?=\/)/)?.[0]).find(Boolean);
    if (!app) return [{ name: basename(target), problem: "aucune app dedans" }];
    // L'exécutable est à la racine, sous un nom sans extension ; une app de développement tient son code dans une bibliothèque à côté.
    const code = readdirSync(app).filter((name) => (!name.includes(".") || name.endsWith(".debug.dylib")) && isMachO(join(app, name)));
    const found = code.map((name) => engineIn(readFileSync(join(app, name)))).find(Boolean);
    return [{ name: code[0] ?? basename(app), problem: engineProblem(found ?? null, direct) }];
  });
}

/** Contrôle un paquet (.aab, .apk, .ipa, .app, .xcarchive). Rend `[{ name, problem }]`. */
export function checkPackage(target, options) {
  if (!existsSync(target)) throw new Error(`${target} : introuvable`);
  if (/\.(aab|apk)$/.test(target)) {
    if (!options.abis?.length) throw new Error("--abis : dire quelles architectures l'app livre");
    return checkAndroid(target, options);
  }
  return checkApple(target, options);
}

function main(argv) {
  const value = (name) => (argv.includes(name) ? argv[argv.indexOf(name) + 1] : undefined);
  const target = argv[0];
  const wanted = value("--direct");
  if (!target || target.startsWith("--") || (wanted !== undefined && !["true", "false"].includes(wanted))) {
    console.error("usage : node core/tools/engine-check.mjs <.aab | .apk | .ipa | .app> [--abis <abi>,<abi>] [--direct true|false]");
    return 2;
  }
  let results;
  try {
    const direct = wanted === undefined ? undefined : wanted === "true";
    results = checkPackage(target, { abis: value("--abis")?.split(",").filter(Boolean), direct });
  } catch (error) {
    console.error(`::error::moteur Rust : ${error.message}`);
    return 1;
  }
  for (const { name, problem } of results) {
    if (problem) console.error(`::error::moteur Rust : ${name} — ${problem}`);
    else console.log(`moteur Rust : ${name}, présent${wanted === undefined ? "" : `, connexion directe ${wanted === "true" ? "allumée" : "éteinte"}`}.`);
  }
  return results.some(({ problem }) => problem) ? 1 : 0;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  process.exit(main(process.argv.slice(2)));
}
