import { existsSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

/**
 * Le raccourci d'imports d'Android TV (`apps/tv/babel/directImports.js`) : un
 * nom pris au baril d'un paquet se lit dans le fichier qui le définit. Un nom
 * mal suivi vaudrait `undefined` à l'exécution, sans une erreur à la
 * construction : ces essais tiennent la réécriture sur les vrais paquets.
 */

const TV = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../apps/tv");
const available = existsSync(resolve(TV, "babel/directImports.js")) && existsSync(resolve(TV, "package.json"));

describe.runIf(available)("les imports directs d'Android TV", () => {
  const require = createRequire(resolve(TV, "package.json"));
  const load = () => createRequire(require.resolve("@react-native/babel-preset"))("@babel/core");
  const transform = (code: string, platform: string, filename = resolve(TV, "src/exemple.ts")): string =>
    load().transformSync(code, {
      filename,
      configFile: false,
      babelrc: false,
      caller: { name: "metro", platform },
      plugins: [resolve(TV, "babel/directImports.js")],
      parserOpts: { plugins: ["typescript", "jsx"] },
    }).code.replaceAll("\"", "'");

  it("vise le fichier d'origine, à travers les barils emboîtés, et garde le nom local", () => {
    const code = transform("import { tvRuntime as runtime, CARD_SIZES } from '@tentacle-tv/tv-core'; runtime(CARD_SIZES);", "android");
    expect(code).toContain("import { tvRuntime as runtime } from '../../../packages/tv-core/src/titles/facts'");
    expect(code).toContain("import { CARD_SIZES } from '../../../packages/tv-core/src/cards/cardSize'");
    expect(code).not.toContain("@tentacle-tv/tv-core'");
  });

  it("suit un sous-baril et un relais (`export { … } from`) de la même façon", () => {
    const relay = transform("export { CARD_SIZES as sizes } from '@tentacle-tv/tv-core/cards';", "android");
    expect(relay).toContain("export { CARD_SIZES as sizes } from '../../../packages/tv-core/src/cards/cardSize'");
  });

  it("laisse tout le reste tel quel : un espace de noms, un nom inconnu, un autre paquet", () => {
    for (const line of ["import * as core from '@tentacle-tv/tv-core';", "import { jamaisVu } from '@tentacle-tv/tv-core';", "import { useQuery } from '@tanstack/react-query';"]) {
      expect(transform(line, "android")).toBe(line);
    }
  });

  it("ne change rien sur Apple TV", () => {
    const line = "import { tvRuntime } from '@tentacle-tv/tv-core';";
    expect(transform(line, "ios")).toBe(line);
  });

  it("l'empreinte du cache se calcule sur les vrais paquets", () => {
    const { createExportIndex } = require("./babel/exportIndex");
    expect(createExportIndex().fingerprint()).toMatch(/^[0-9a-f]{16}$/);
  });
  // Lire et analyser un millier de fichiers : des secondes sur une machine chargée.
}, 60_000);
