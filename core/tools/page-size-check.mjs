#!/usr/bin/env node
// La garde des PAGES DE 16 Ko (Android 15 et plus, exigée par Google Play).
//
// Sur un appareil à pages de 16 Ko, une bibliothèque 64 bits dont les segments sont alignés sur
// 4 Ko ne se charge pas : l'app meurt au lancement, et rien ne le dit sur un appareil à pages de
// 4 Ko. On lit donc l'en-tête ELF de chaque `.so` : tout segment PT_LOAD d'une bibliothèque
// 64 bits (arm64-v8a, x86_64) doit être aligné sur 16 384 octets au moins, et sa place dans le
// fichier congrue à son adresse. Les 32 bits (armeabi-v7a, x86) ne sont pas concernées : aucun
// appareil 32 bits n'a de pages de 16 Ko.
//
//   node core/tools/page-size-check.mjs packages/core-native/android/src/main/jniLibs
//   node core/tools/page-size-check.mjs app-release.aab lib.so   # un paquet (`unzip`), un fichier
//
// Sort en erreur si une bibliothèque est mal alignée, illisible, ou si RIEN n'a été trouvé : une
// garde qui ne lit rien ne garde rien. Zéro dépendance. Essais : page-size-check.test.mjs.
import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

export const PAGE_SIZE = 16_384;
const PT_LOAD = 1;

/**
 * Lit un fichier ELF petit-boutiste. Rend `{ bits, loads: [{ align, offset, address }] }`.
 * @param {Buffer} bytes
 */
export function readElf(bytes) {
  if (bytes.length < 52 || bytes.readUInt32BE(0) !== 0x7f454c46) throw new Error("ce n'est pas un fichier ELF");
  if (bytes[5] !== 1) throw new Error("ELF gros-boutiste, inattendu sur Android");
  const wide = bytes[4] === 2;
  const word = (at) => (wide ? Number(bytes.readBigUInt64LE(at)) : bytes.readUInt32LE(at));
  const table = word(wide ? 32 : 28);
  const size = bytes.readUInt16LE(wide ? 54 : 42);
  const count = bytes.readUInt16LE(wide ? 56 : 44);
  const loads = [];
  for (let i = 0; i < count; i += 1) {
    const at = table + i * size;
    if (bytes.readUInt32LE(at) !== PT_LOAD) continue;
    loads.push({
      offset: word(at + (wide ? 8 : 4)),
      address: word(at + (wide ? 16 : 8)),
      align: word(at + (wide ? 48 : 28)),
    });
  }
  return { bits: wide ? 64 : 32, loads };
}

/** Le défaut d'une bibliothèque, ou `null` si elle se charge sur des pages de 16 Ko. */
export function pageSizeProblem({ bits, loads }) {
  if (loads.length === 0) return "aucun segment à charger (PT_LOAD)";
  if (bits === 32) return null;
  for (const { align, offset, address } of loads) {
    if (align < PAGE_SIZE) return `segment aligné sur ${align} octets, il en faut ${PAGE_SIZE}`;
    if ((address - offset) % PAGE_SIZE !== 0) return `segment à l'adresse ${address}, non congrue à sa place ${offset}`;
  }
  return null;
}

/** Les `.so` d'un dossier, sous-dossiers compris. */
function libraries(directory) {
  return readdirSync(directory, { withFileTypes: true }).flatMap((entry) => {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) return libraries(path);
    return entry.name.endsWith(".so") ? [path] : [];
  });
}

/** Contrôle un fichier, un dossier ou un paquet (.aab, .apk, .aar). Rend `[{ name, bits, problem }]`. */
export function checkTarget(target) {
  if (!existsSync(target)) throw new Error(`${target} : introuvable`);
  if (/\.(aab|apk|aar)$/.test(target)) {
    const out = mkdtempSync(join(tmpdir(), "tentacle-pages-"));
    try {
      execFileSync("unzip", ["-q", "-o", target, "*.so", "-d", out], { stdio: ["ignore", "ignore", "pipe"] });
      return inspect(libraries(out), out);
    } finally {
      rmSync(out, { recursive: true, force: true });
    }
  }
  return inspect(statSync(target).isDirectory() ? libraries(target) : [target], target);
}

function inspect(paths, base) {
  return paths.sort().map((path) => {
    const name = path === base ? path : path.slice(base.length + 1);
    try {
      const elf = readElf(readFileSync(path));
      return { name, bits: elf.bits, problem: pageSizeProblem(elf) };
    } catch (error) {
      return { name, bits: 0, problem: `illisible : ${error.message}` };
    }
  });
}

function main(targets) {
  if (targets.length === 0) {
    console.error("usage : node core/tools/page-size-check.mjs <dossier | paquet | .so>…");
    return 2;
  }
  let failed = false;
  for (const target of targets) {
    let results;
    try {
      results = checkTarget(target);
    } catch (error) {
      console.error(`::error::pages de 16 Ko : ${error.message}`);
      failed = true;
      continue;
    }
    if (results.length === 0) {
      console.error(`::error::pages de 16 Ko : aucune bibliothèque .so dans ${target}`);
      failed = true;
    }
    for (const { name, problem } of results.filter((result) => result.problem)) {
      console.error(`::error::pages de 16 Ko : ${name} — ${problem}`);
      failed = true;
    }
    const wide = results.filter((result) => result.bits === 64 && !result.problem).length;
    const narrow = results.filter((result) => result.bits === 32 && !result.problem).length;
    console.log(`${target} : ${wide} bibliothèque(s) 64 bits alignée(s) sur 16 Ko, ${narrow} en 32 bits (non concernées).`);
  }
  return failed ? 1 : 0;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  process.exit(main(process.argv.slice(2)));
}
