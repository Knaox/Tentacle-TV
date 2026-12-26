import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { describe, expect, it } from "vitest";

const SRC = join(__dirname, "..");

/** Le fichier qu'un import désigne dans l'app, ou `null` : un paquet, un module natif, un type. */
function fileOf(from: string, name: string): string | null {
  const base = name.startsWith("@/") ? join(SRC, name.slice(2)) : name.startsWith(".") ? join(dirname(from), name) : null;
  if (base === null) return null;
  return [`${base}.ts`, `${base}.tsx`, join(base, "index.ts")].find(existsSync) ?? null;
}

/** Tout ce qu'un fichier charge, de proche en proche (les imports de types n'existent plus à l'exécution). */
function loadedBy(file: string, seen = new Set<string>()): Set<string> {
  const names = [...readFileSync(file, "utf8").matchAll(/^(?:import|export)\s+(?!type\b)(?:[^;]*?\sfrom\s+)?"([^"]+)"/gm)];
  for (const [, name] of names) {
    const next = fileOf(file, name);
    if (next === null || seen.has(next)) continue;
    seen.add(next);
    loadedBy(next, seen);
  }
  return seen;
}

describe("les réglages du hors ligne au chargement", () => {
  // Ils s'abonnent dès leur chargement : pris dans une boucle, ils appellent une fonction qui n'existe pas encore, et
  // l'app s'arrête avant son premier écran. Ni les types ni les autres essais ne le voient.
  it("ne chargent rien qui les charge", () => {
    const settings = join(__dirname, "settings.ts");
    const loaded = loadedBy(settings);
    expect(loaded.has(join(__dirname, "engine/mirror.ts"))).toBe(true);
    expect(loaded.has(settings)).toBe(false);
  });
});
