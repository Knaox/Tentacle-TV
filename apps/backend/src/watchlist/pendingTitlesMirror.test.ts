/**
 * Le verrou du miroir des titres à la demande : le contrat DOIT être l'octet pour octet celui de
 * `packages/shared/src/watchlist/`.
 *
 *   cp packages/shared/src/watchlist/pendingTitles.ts apps/backend/src/watchlist/
 */

import { existsSync, readFileSync } from "fs";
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

describe("miroir des titres à la demande", () => {
  it("pendingTitles.ts est identique octet pour octet à celui de shared", () => {
    const root = repoRoot();
    expect(readFileSync(join(root, "apps/backend/src/watchlist/pendingTitles.ts"), "utf8"))
      .toBe(readFileSync(join(root, "packages/shared/src/watchlist/pendingTitles.ts"), "utf8"));
  });
});
