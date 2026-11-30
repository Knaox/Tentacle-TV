/**
 * Le verrou du miroir du CONTRAT DES VUES : chaque fichier de
 * `packages/shared/src/plugins/views/` (hors tests) DOIT être recopié octet
 * pour octet ici — le backend ne dépend pas de `@tentacle-tv/shared`. Une
 * lecture qui divergerait laisserait passer côté serveur ce que les apps
 * refusent, ou l'inverse. La source est SHARED ; on modifie là-bas, puis :
 *
 *   cp packages/shared/src/plugins/views/*.ts apps/backend/src/plugins/views/   (sans les *.test.ts)
 */

import { existsSync, readdirSync, readFileSync } from "fs";
import { dirname, join } from "path";
import { describe, expect, it } from "vitest";

function repoRoot(): string {
  let folder = process.cwd();
  while (!existsSync(join(folder, "pnpm-workspace.yaml"))) {
    const parent = dirname(folder);
    if (parent === folder) throw new Error("racine du dépôt introuvable");
    folder = parent;
  }
  return folder;
}

const SHARED = "packages/shared/src/plugins/views";
const MIRROR = "apps/backend/src/plugins/views";
const sources = (folder: string) =>
  readdirSync(join(repoRoot(), folder)).filter((name) => name.endsWith(".ts") && !name.endsWith(".test.ts")).sort();

describe("miroir du contrat des vues", () => {
  it("les mêmes fichiers des deux côtés", () => {
    expect(sources(MIRROR)).toEqual(sources(SHARED));
  });

  it.each(sources(SHARED))("%s est identique octet pour octet", (name) => {
    const root = repoRoot();
    expect(readFileSync(join(root, MIRROR, name), "utf8")).toBe(readFileSync(join(root, SHARED, name), "utf8"));
  });
});
