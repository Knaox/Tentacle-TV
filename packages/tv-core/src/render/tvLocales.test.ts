import { existsSync, readFileSync, statSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

/**
 * Les textes retirés de l'app Android TV (`apps/tv/babel/tvLocales.js`) : on
 * suit les imports depuis l'entrée de l'app, comme le fait la construction, et
 * aucun fichier atteint ne doit nommer un espace retiré — sinon l'écran
 * montrerait la clé à la place du texte.
 */

const TV = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../apps/tv");
const available = existsSync(resolve(TV, "babel/tvLocales.js")) && existsSync(resolve(TV, "package.json"));
const VARIANTS = [".android.tsx", ".android.ts", ".tsx", ".ts", ".js", "/index.android.ts", "/index.android.tsx", "/index.ts", "/index.tsx"];

const fileAt = (base: string): string | null =>
  [base, ...VARIANTS.map((v) => base + v)].find((f) => existsSync(f) && statSync(f).isFile()) ?? null;

type Origin = { file: string } | null;

/** Les fichiers que l'app Android atteint, chaque nom suivi jusqu'à son fichier. */
function reached(originOf: (from: string, request: string, name: string) => Origin): Map<string, string> {
  const seen = new Map<string, string>();
  const todo = [resolve(TV, "index.js")];
  while (todo.length) {
    const file = todo.pop() as string;
    if (seen.has(file)) continue;
    const code = readFileSync(file, "utf8");
    seen.set(file, code);
    for (const [, clause, request] of code.matchAll(/(?:import|export)\s+([^;"']*?)\s*from\s*["']([^"']+)["']/g)) {
      const names = clause.startsWith("type ") ? [] : [...(clause.match(/\{([^}]*)\}/)?.[1] ?? "").matchAll(/(?:^|,)\s*(type\s+)?(\w+)/g)].filter((m) => !m[1]).map((m) => m[2]);
      const own = request.startsWith(".") ? fileAt(resolve(dirname(file), request)) : null;
      for (const name of names) {
        const target = originOf(file, request, name)?.file ?? own;
        if (target) todo.push(target);
      }
      if (!names.length && own && !clause.startsWith("type ")) todo.push(own);
    }
    for (const [, request] of code.matchAll(/(?:import|require)\(\s*["'](\.[^"']+)["']\s*\)|^import\s+["'](\.[^"']+)["']/gm)) {
      const own = request ? fileAt(resolve(dirname(file), request)) : null;
      if (own) todo.push(own);
    }
  }
  return seen;
}

describe.runIf(available)("les textes retirés d'Android TV", () => {
  const require = createRequire(resolve(TV, "package.json"));
  const { UNUSED_NAMESPACES } = require("./babel/tvLocales") as { UNUSED_NAMESPACES: string[] };

  it("aucun fichier atteint par l'app ne nomme un espace retiré", () => {
    const { createExportIndex } = require("./babel/exportIndex");
    const files = reached(createExportIndex().originOf);
    // Un parcours qui s'arrêterait en route ne prouverait rien.
    expect(files.size).toBeGreaterThan(1000);
    const named: string[] = [];
    const pattern = new RegExp(`["'\`](${UNUSED_NAMESPACES.join("|")})["'\`:]`, "g");
    for (const [file, code] of files) {
      if (file.includes("/i18n/")) continue;
      for (const [, ns] of code.matchAll(pattern)) named.push(`${ns} : ${file.split("/Tentacle-TV/").pop()}`);
    }
    expect(named).toEqual([]);
  });

  it("chaque espace retiré existe bien dans les deux langues", () => {
    for (const language of ["fr", "en"]) {
      const index = readFileSync(resolve(TV, `../../packages/shared/src/i18n/locales/${language}/index.ts`), "utf8");
      expect(UNUSED_NAMESPACES.filter((ns) => !new RegExp(`import ${ns} from`).test(index))).toEqual([]);
    }
  });
}, 60_000);
