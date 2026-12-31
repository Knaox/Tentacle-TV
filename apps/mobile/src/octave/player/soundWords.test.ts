/** Les mots que le natif écrit au moteur, et ceux qu'il en lit : les mêmes des deux côtés, et sur les deux téléphones. */
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const MODULE = join(__dirname, "../../../modules/octave-audio");
const CORE = join(__dirname, "../../../../../core/crates/tentacle-core/src");
const all = (dir: string, ext: RegExp) => readdirSync(dir).filter((name) => ext.test(name)).map((name) => readFileSync(join(dir, name), "utf8")).join("\n");
const swift = all(join(MODULE, "ios"), /\.swift$/);
const kotlin = all(join(MODULE, "android/src/main/java/expo/modules/octaveaudio"), /\.kt$/);
const rust = (path: string) => readFileSync(join(CORE, path), "utf8");

/** `VariantName {` ou `VariantName,` d'une énumération : le mot qui traverse, `variantName`. */
function words(source: string, name: string): string[] {
  const body = source.slice(source.indexOf(`pub enum ${name} {`)).split("\n}")[0];
  return [...body.matchAll(/^ {4}([A-Z]\w*)(?: \{|,)/gm)].map(([, word]) => word[0].toLowerCase() + word.slice(1));
}

describe("ce que le son et le moteur se disent", () => {
  it("chaque ordre du moteur est entendu sur les deux téléphones", () => {
    const orders = words(rust("octave/player/model.rs"), "EngineCommand");
    expect(orders).toContain("configure");
    for (const order of orders) {
      expect(swift, order).toContain(`case "${order}"`);
      expect(kotlin, order).toContain(`"${order}" ->`);
    }
  });

  it("chaque fait du système se dit avec les mots du moteur", () => {
    const facts = words(rust("sound/mod.rs"), "SoundFact");
    expect(facts).toEqual(["cut", "otherMedia", "back", "outputLost"]);
    for (const fact of facts) expect(kotlin, fact).toContain(`sound("${fact}"`);
    // L'iPhone ne sait pas dire qu'une autre app joue : il dit où l'on est.
    for (const fact of facts.filter((one) => one !== "otherMedia")) expect(swift, fact).toContain(`"fact": "${fact}"`);
    for (const place of ["inFront", "locked", "sharedScreen"]) expect(swift).toContain(`"${place}":`);
  });

  it("chaque nouvelle des widgets est entendue ; les playlists, sur l'iPhone seulement", () => {
    for (const news of words(rust("octave/listening/widget.rs"), "WidgetNews")) {
      expect(swift, news).toContain(`case "${news}"`);
      if (news !== "playlists") expect(kotlin, news).toContain(`"${news}" ->`);
    }
  });
});
