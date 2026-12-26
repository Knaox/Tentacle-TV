/**
 * Le verrou du miroir de la connexion rapide : le contrat DOIT être l'octet
 * pour octet celui de `packages/shared/src/quickConnect/`.
 *
 *   cp packages/shared/src/quickConnect/quickConnect{Contract,Invite}.ts apps/backend/src/quickConnect/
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

describe("miroir de la connexion rapide", () => {
  it.each(["quickConnectContract.ts", "quickConnectInvite.ts"])("%s est identique octet pour octet à celui de shared", (file) => {
    const root = repoRoot();
    expect(readFileSync(join(root, "apps/backend/src/quickConnect", file), "utf8"))
      .toBe(readFileSync(join(root, "packages/shared/src/quickConnect", file), "utf8"));
  });
});
