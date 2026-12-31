import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

/**
 * Jamais de texte focalisable. Sur Android, `accessible` rend une vue
 * focalisable : un titre lu par un lecteur d'écran prenait le focus, sans rien
 * montrer. La refonte passe par `READABLE` (`redesign/text/readable`), qui dit
 * la même chose à chaque plateforme sans en faire une cible.
 */
const SOURCES = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../apps/tv/src");

describe.runIf(existsSync(SOURCES))("aucun texte n'est une cible", () => {
  it("la refonte n'écrit jamais `accessible` nu sur une vue", () => {
    const named: string[] = [];
    for (const folder of ["redesign", "redesignWiring"]) {
      for (const file of readdirSync(join(SOURCES, folder), { recursive: true }) as string[]) {
        if (!file.endsWith(".tsx")) continue;
        readFileSync(join(SOURCES, folder, file), "utf8").split("\n").forEach((line, i) => {
          if (/^\s*accessible\s*$|<[\w.]+[^>]*\saccessible(?=[\s/>])(?!=)/.test(line)) named.push(`${folder}/${file}:${i + 1}`);
        });
      }
    }
    expect(named).toEqual([]);
  });
});
