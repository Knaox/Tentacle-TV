#!/usr/bin/env node
// La règle des SEPT JOURS, pour les dépendances Rust : aucune version du
// verrou (`Cargo.lock`) publiée depuis moins de sept jours — le temps que le
// registre repère et retire une version piégée. C'est le pendant de
// `minimumReleaseAge` de pnpm, que cargo n'a pas.
//
//   node core/tools/crate-age.mjs                     # tout le verrou (une requête par seconde)
//   node core/tools/crate-age.mjs --changed           # seulement ce qui diffère de HEAD
//   node core/tools/crate-age.mjs --since origin/main # seulement ce qui diffère de cette référence (la CI)
//
// Sort en erreur si une version est trop jeune ; la liste dit lesquelles.
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const MIN_AGE_DAYS = 7;
// Le registre demande aux outils de se nommer et de ne pas dépasser une requête par seconde.
const USER_AGENT = "crate-age-check/1.0";

/** Les paquets du registre dans un texte de verrou : « nom version ». */
function registryPackages(lockText) {
  const packages = new Set();
  for (const block of lockText.split("[[package]]").slice(1)) {
    const name = /^name = "(.+)"$/m.exec(block)?.[1];
    const version = /^version = "(.+)"$/m.exec(block)?.[1];
    if (name && version && /^source = "registry\+/m.test(block)) packages.add(`${name} ${version}`);
  }
  return packages;
}

let wanted = registryPackages(readFileSync(resolve(root, "Cargo.lock"), "utf8"));
const sinceIndex = process.argv.indexOf("--since");
const since = sinceIndex >= 0 ? process.argv[sinceIndex + 1] : process.argv.includes("--changed") ? "HEAD" : null;
if (since) {
  let before = new Set();
  try {
    before = registryPackages(execFileSync("git", ["show", `${since}:Cargo.lock`], { cwd: root, encoding: "utf8" }));
  } catch {
    // Pas de verrou à cette référence : tout est nouveau.
  }
  wanted = new Set([...wanted].filter((entry) => !before.has(entry)));
}

const tooYoung = [];
const unknown = [];
const now = Date.now();
for (const entry of [...wanted].sort()) {
  const [name, version] = entry.split(" ");
  try {
    const response = await fetch(`https://crates.io/api/v1/crates/${name}/${version}`, { headers: { "User-Agent": USER_AGENT } });
    if (!response.ok) throw new Error(`HTTP ${response.status}`);
    const published = Date.parse((await response.json()).version.created_at);
    const ageDays = (now - published) / 86_400_000;
    if (!(ageDays >= MIN_AGE_DAYS)) tooYoung.push(`${entry} — publiée il y a ${ageDays.toFixed(1)} j`);
  } catch (error) {
    unknown.push(`${entry} — ${error.message}`);
  }
  await new Promise((done) => setTimeout(done, 1000));
}

console.log(`${wanted.size} versions contrôlées.`);
if (unknown.length > 0) console.log(`Âge non lu (${unknown.length}) :\n  ${unknown.join("\n  ")}`);
if (tooYoung.length > 0) {
  console.error(`Publiées depuis moins de ${MIN_AGE_DAYS} jours (${tooYoung.length}) :\n  ${tooYoung.join("\n  ")}`);
  process.exit(1);
}
if (unknown.length > 0) process.exit(2);
console.log(`Toutes ont plus de ${MIN_AGE_DAYS} jours.`);
