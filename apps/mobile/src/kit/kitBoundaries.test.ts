import { readFileSync, readdirSync } from "node:fs";
import { join, relative } from "node:path";
import { describe, expect, it } from "vitest";
import { GLYPHS } from "./icons/glyphs.generated";

const KIT = __dirname;
const files = readdirSync(KIT, { recursive: true, encoding: "utf8" })
  .filter((file) => /\.tsx?$/.test(file) && !file.endsWith(".test.ts"))
  .map((file) => ({ file: relative(KIT, join(KIT, file)), text: readFileSync(join(KIT, file), "utf8") }));

describe("les frontières du kit", () => {
  it("la galerie ne s'atteint que par sa route, derrière une condition que Metro réduit à la construction", () => {
    // Un banc (`shell/bench/`) prend ses films d'essai à la galerie : il vit derrière la même condition.
    const outside = files.filter(({ file }) => !file.startsWith("gallery") && !file.includes("/bench/"));
    expect(outside.filter(({ text }) => /from "[^"]*gallery/.test(text)).map(({ file }) => file)).toEqual([]);
    const route = readFileSync(join(KIT, "../../app/dev/kit.tsx"), "utf8");
    expect(route).toContain('= __DEV__ || process.env.EXPO_PUBLIC_TENTACLE_GALLERY === "1"\n  ? require(');
    expect(route).not.toMatch(/^import .*gallery/m);
  });

  it("aucun texte ne porte le mot que l'App Store refuse", () => {
    const written = files.filter(({ file }) => file !== "icons/glyphs.generated.ts");
    expect(written.filter(({ text }) => /télécharg|download/i.test(text)).map(({ file }) => file)).toEqual([]);
  });

  it("chaque icône nommée existe dans la police", () => {
    const named = files.flatMap(({ file, text }) => [...text.matchAll(/"([a-z_]+-(?:regular|bold|fill|glyph))"/g)].map(([, name]) => ({ file, name })));
    expect(named.length).toBeGreaterThan(30);
    expect(named.filter(({ name }) => !(name in GLYPHS))).toEqual([]);
    // Une bascule a ses deux visages.
    const toggles = files.find(({ file }) => file.endsWith("RoundButton.tsx"))!.text.match(/type ToggleIcon = ([^;]+);/)![1];
    for (const [, name] of toggles.matchAll(/"(\w+)"/g)) expect([`${name}-fill` in GLYPHS, `${name}-regular` in GLYPHS], name).toEqual([true, true]);
  });
});
