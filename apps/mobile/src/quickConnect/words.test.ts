import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { i18n, initI18n } from "@tentacle-tv/shared";

const SRC = join(__dirname, "..");
const FILES = [
  ...["quickConnect", "components/pair"].flatMap((dir) => readdirSync(join(SRC, dir)).filter((name) => /(?<!\.test)\.tsx?$/.test(name)).map((name) => join(SRC, dir, name))),
  join(SRC, "screens/PairTVScreen.tsx"), join(SRC, "screens/settings/DevicesScreen.tsx"),
];

/** Les clés écrites en toutes lettres dans un fichier : `t("espace:clé")`, ou `t("clé")` dans le premier espace demandé. */
function keysOf(file: string): string[] {
  const text = readFileSync(file, "utf8");
  const first = /useTranslation\(\[?"(\w+)"/.exec(text)?.[1] ?? "quickConnect";
  const calls = [...text.matchAll(/\bt\(((?:[^()]|\([^()]*\))*)\)/g)].map(([, inside]) => inside.replace(/\{[^{}]*\}/g, ""));
  const named = calls.flatMap((inside) => [...inside.matchAll(/"([\w:.]+)"/g)].map(([, key]) => key)).filter((key) => /[:.]/.test(key) || /^[a-z]+[A-Za-z]+$/.test(key));
  return named.map((key) => (key.includes(":") ? key : `${first}:${key}`));
}

describe("les mots de la connexion rapide et de « Jumeler votre TV »", () => {
  const used = [...new Set(FILES.flatMap(keysOf))].filter((key) => !/:(tv|request|approve|deny|invite|expired)$/.test(key) || key.includes("."));

  it("existent tous dans les deux langues, sans le mot que les boutiques refusent", async () => {
    await initI18n({ lng: "fr" });
    expect(used.length).toBeGreaterThan(60);
    for (const lng of ["fr", "en"]) {
      const lost = used.filter((key) => !i18n.exists(key, { lng }));
      expect(lost, lng).toEqual([]);
      for (const key of used) expect(String(i18n.t(key as never, { lng } as never)), key).not.toMatch(/t[ée]l[ée]charg|download/i);
    }
  });
});
